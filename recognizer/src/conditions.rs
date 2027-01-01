//! Conditions and counts.

use super::*;

/// What "for each …" counts (lowercase, after "for each ").
pub(super) fn parse_count(text: &str) -> Option<Count> {
	Some(match text {
		"card in your trash" => Count::CardsInTrash,
		"card with my name in your trash" => Count::NamedInTrash,
		"battlefield you've conquered this turn" => Count::Conquered,
		"point you scored from holding this turn" => Count::HoldPoints,
		"exhausted unit you control" => Count::ExhaustedUnits,
		"gear you control" => Count::Gear,
		"of your [mighty] units" => Count::MightyUnits,
		"card you've played this turn" => Count::CardsPlayed,
		"rune you control" => Count::Runes,
		"friendly unit" => Count::Units,
		"battlefield you or allies control" | "battlefield you control" => Count::Battlefields,
		"other battlefield you or allies control" | "other battlefield you control" => {
			Count::OtherBattlefields
		}
		"friendly gear" => Count::Gear,
		"other exhausted unit you control" => Count::OtherExhaustedUnits,
		"token unit you control" => Count::TokenUnits,
		// rules: count.pet-tags.
		"of the following tags among your units — bird, cat, dog, and poro" => Count::PetTags,
		_ => Count::Objects(counted_objects(text)?),
	})
}

/// The objects a count names, in the singular or the plural (lowercase): "enemy unit here", "of
/// your units with [temporary] at my battlefield", "friendly gear here".
pub(super) fn counted_objects(text: &str) -> Option<Query> {
	let text = text.strip_prefix("of ").unwrap_or(text);
	// "with [temporary]": a printed keyword, before or after the place.
	let (text, keyword) = match text.split_once(" with [") {
		Some((before, rest)) => {
			let (keyword, after) = rest.split_once(']')?;
			(format!("{before}{after}"), Some(Keyword::parse(keyword)?))
		}
		None => (text.to_string(), None),
	};
	let (noun, place) = if let Some(rest) = text
		.strip_suffix(" here")
		.or_else(|| text.strip_suffix(" at my battlefield"))
	{
		(rest, TargetPlace::Here)
	} else if let Some(rest) = text
		.strip_suffix(" at battlefields")
		.or_else(|| text.strip_suffix(" at a battlefield"))
	{
		(rest, TargetPlace::Battlefield)
	} else {
		(text.as_str(), TargetPlace::Board)
	};
	let (what, whose, other) = match noun {
		"friendly unit" | "friendly units" | "your units" | "unit you control"
		| "units you control" => (Chooses::Unit, Side::Friendly, false),
		"other friendly unit"
		| "other friendly units"
		| "your other units"
		| "other unit you control"
		| "other units you control" => (Chooses::Unit, Side::Friendly, true),
		"enemy unit" | "enemy units" => (Chooses::Unit, Side::Enemy, false),
		"friendly gear" | "your gear" | "gear you control" => {
			(Chooses::Gear, Side::Friendly, false)
		}
		"enemy gear" => (Chooses::Gear, Side::Enemy, false),
		_ => return None,
	};
	Some(
		Query::from(TargetKind::new(what, whose, place, other)).filtered(TargetFilter {
			keyword,
			..TargetFilter::NONE
		}),
	)
}

/// "If you played this from your hand, draw 1." -> the condition and "draw 1." (the text is
/// returned whole when it starts with no known condition).
pub(super) fn split_condition(text: &str) -> (Option<Condition>, &str) {
	let text = text.trim();
	let condition = text
		.get(..3)
		.filter(|start| start.eq_ignore_ascii_case("if "))
		.and_then(|_| text.split_once(", "))
		.and_then(|(condition, rest)| Some((parse_condition(&condition[3..])?, rest)));
	match condition {
		Some((condition, rest)) => (Some(condition), rest),
		None => (None, text),
	}
}

/// "you played this from your hand", "I died alone", "it is the only unit you control there",
/// "you control 3 or more other gear", "you control a Poro" …
pub(super) fn parse_condition(text: &str) -> Option<Condition> {
	let text = text.trim().trim_end_matches('.');
	let lower = text.to_ascii_lowercase();
	let me = Subject::Me;
	let it = Subject::It;
	// "you have 4+ units at that battlefield" (a legend's conquest: rules: trigger.conquer).
	if let Some(number) = lower
		.strip_prefix("you have ")
		.and_then(|rest| {
			rest.strip_suffix("+ units at that battlefield")
				.or_else(|| rest.strip_suffix("+ units here"))
		})
		.and_then(|number| number.parse::<u32>().ok())
	{
		return Some(Condition::at_least(
			Count::Objects(Query::units(Side::Friendly, TargetPlace::Here, false)),
			number,
		));
	}
	// "you've spent {4} or more to play a spell this turn", "you spent {4} or more" (rules:
	// count.spent).
	fn spent(rest: &str) -> Option<(u32, &str)> {
		let (number, tail) = rest.strip_prefix('{')?.split_once("} or more")?;
		Some((number.parse().ok()?, tail))
	}
	if let Some((number, tail)) = lower
		.strip_prefix("you've spent ")
		.or_else(|| lower.strip_prefix("you have spent "))
		.and_then(spent)
		&& tail == " to play a spell this turn"
	{
		return Some(Condition::at_least(Count::SpellSpent, number));
	}
	if let Some((number, "")) = lower.strip_prefix("you spent ").and_then(spent) {
		return Some(Check::Spent { min: number }.into());
	}
	// "you assigned 3 or more excess damage" (rules: combat.excess).
	if let Some(number) = lower
		.strip_prefix("you assigned ")
		.and_then(|rest| rest.strip_suffix(" or more excess damage"))
		.and_then(|number| number.parse::<u32>().ok())
	{
		return Some(Condition::at_least(Count::ExcessDamage, number));
	}
	Some(match lower.as_str() {
		"you played this from your hand" | "you played me from your hand" => {
			Check::PlayedFromHand.into()
		}
		"you paid the additional cost" => Check::PaidAdditional.into(),
		// The kind was checked as it was shown off.
		"you showed off"
		| "you showed off a card"
		| "you showed off a unit"
		| "you showed off a gear" => Check::ShowedOff.into(),
		"i died alone" | "i'm alone" | "i am alone" => Check::Alone { who: me }.into(),
		"i didn't die alone" | "i'm not alone" => !Check::Alone { who: me },
		"it is the only unit you control there" | "it's the only unit you control there" => {
			Check::Alone { who: it }.into()
		}
		"i was [mighty]" | "i'm [mighty]" => Check::Mighty { who: me }.into(),
		"it's [mighty]" | "it is [mighty]" => Check::Mighty { who: it }.into(),
		// "it has 3 Might or less" (rules: condition.might).
		_ if lower.starts_with("it has ") && lower.contains(" might or ") => {
			let rest = lower.strip_prefix("it has ")?;
			let (amount, side) = rest.split_once(" might or ")?;
			let amount: u32 = amount.parse().ok()?;
			let bounds = match side {
				"less" => Bounds::at_most(amount),
				"more" => Bounds::at_least(amount),
				_ => return None,
			};
			Check::Might { who: it, bounds }.into()
		}
		"i'm [empowered]" | "this is [empowered]" => Check::Empowered { who: me }.into(),
		"it's [empowered]" | "it is [empowered]" => Check::Empowered { who: it }.into(),
		// Shock Blast (rules: condition.control, cost.discount).
		"you control something that's [empowered]" => Condition::at_least(
			Count::Objects(
				Query::from(TargetKind::new(
					Chooses::Permanent,
					Side::Friendly,
					TargetPlace::Board,
					false,
				))
				.filtered(TargetFilter {
					empowered: true,
					..TargetFilter::NONE
				}),
			),
			1,
		),
		"you control a facedown card at a battlefield" | "you control a facedown card" => {
			Check::Facedown.into()
		}
		"your rune deck is empty" => Condition::at_most(Count::RunesInDeck, 0),
		"you control this battlefield" => Check::ControlsThisBattlefield.into(),
		// rules: count.xp-gained, count.power-spent.
		"you've gained xp this turn" | "you have gained xp this turn" => {
			Condition::at_least(Count::XpGained, 1)
		}
		"you've spent at least [rainbow][rainbow] this turn" => {
			Condition::at_least(Count::PowerSpent, 2)
		}
		"you've chosen an enemy unit this turn" => Condition::at_least(Count::ChoseEnemyUnits, 1),
		// Gutter Palace.
		"you have exactly 4 cards in hand and exactly 4 units at battlefields" => {
			Condition::exactly(Count::CardsInHand, 4).and(Condition::exactly(
				Count::Objects(Query::units(
					Side::Friendly,
					TargetPlace::Battlefield,
					false,
				)),
				4,
			))
		}
		// Swain, Visionary.
		"you've played a non-token unit, a non-token gear, and a spell this turn" => {
			let played = |what| -> Condition {
				Check::PlayedThisTurn {
					min: 0,
					opponent: false,
					what,
					non_token: true,
				}
				.into()
			};
			played(Chooses::Unit)
				.and(played(Chooses::Gear))
				.and(played(Chooses::Spell))
		}
		"it's already buffed" | "it's buffed" | "it is buffed" => Check::Buffed { who: it }.into(),
		// rules: condition.fewer-runes.
		"you control fewer runes than an opponent" => Check::FewerRunes.into(),
		"it's attacking" | "it is attacking" => {
			Condition::from(Check::InCombat { who: it }).and(!Check::Defending { who: it })
		}
		"an opponent controls a battlefield" => Check::OpponentControlsBattlefield.into(),
		"an opponent's score is within 3 points of the victory score" => {
			Check::OpponentNearVictory { within: 3 }.into()
		}
		"your score is not within 3 points of the victory score" => {
			Check::NotNearVictory { within: 3 }.into()
		}
		"you control no other units" => Check::NoOtherUnits.into(),
		"a unit died this turn" | "a unit has died this turn" => Check::DiedThisTurn {
			beginning: false,
			friendly: true,
			enemy: true,
			gear: false,
		}
		.into(),
		"a friendly unit died this turn" | "a friendly unit has died this turn" => {
			Check::DiedThisTurn {
				beginning: false,
				friendly: true,
				enemy: false,
				gear: false,
			}
			.into()
		}
		"a friendly unit or gear died this turn" => Check::DiedThisTurn {
			beginning: false,
			friendly: true,
			enemy: false,
			gear: true,
		}
		.into(),
		"an enemy unit died this turn" | "an enemy unit has died this turn" => {
			Check::DiedThisTurn {
				beginning: false,
				friendly: false,
				enemy: true,
				gear: false,
			}
			.into()
		}
		"it's not your turn" | "it is not your turn" => Check::NotYourTurn.into(),
		"you've discarded a card this turn" | "you have discarded a card this turn" => {
			Check::Discarded.into()
		}
		"you've played a unit or gear to a battlefield this turn"
		| "you have played a unit or gear to a battlefield this turn" => {
			Check::PlayedToBattlefield.into()
		}
		"it's your turn" | "it is your turn" => !Check::NotYourTurn,
		// From "When you play your second card in a turn".
		"you've played exactly 1 cards this turn" => Condition::exactly(Count::CardsPlayed, 1),
		"you've played exactly 2 cards this turn" => Condition::exactly(Count::CardsPlayed, 2),
		"you've played exactly 3 cards this turn" => Condition::exactly(Count::CardsPlayed, 3),
		"there is exactly one other unit you control here" => {
			Condition::exactly(Count::OtherUnitsHere, 1)
		}
		"there is a ready enemy unit here" => Check::ReadyEnemyHere.into(),
		// Jarvan IV, Martial Paragon.
		"there is a friendly gear with [deploy] here" => Condition::at_least(
			Count::Objects(
				Query::from(TargetKind::new(
					Chooses::Gear,
					Side::Friendly,
					TargetPlace::Here,
					false,
				))
				.filtered(TargetFilter {
					keyword: Some(Keyword::Deploy),
					..TargetFilter::NONE
				}),
			),
			1,
		),
		"you have a card with my name in your trash" => Condition::at_least(Count::NamedInTrash, 1),
		"you control a battlefield with exactly two units there" => Check::PairedBattlefield.into(),
		"it's already stunned" | "it's stunned" | "it is stunned" => {
			Check::Stunned { who: it }.into()
		}
		"an opponent controls a stunned unit" => Condition::at_least(
			Count::Objects(
				Query::units(Side::Enemy, TargetPlace::Board, false).filtered(TargetFilter {
					stunned: true,
					..TargetFilter::NONE
				}),
			),
			1,
		),
		"an enemy unit is alone here" => Check::EnemyAloneHere.into(),
		"you control a facedown card here" => Check::FacedownHere.into(),
		"you play me to a battlefield" | "i am at a battlefield" | "i'm at a battlefield" => {
			Check::AtBattlefield {
				who: me,
				controlled: false,
			}
			.into()
		}
		_ => {
			let number = |word: &str| -> Option<u32> {
				match word {
					"one" => Some(1),
					"two" => Some(2),
					"three" => Some(3),
					"four" => Some(4),
					other => other.parse().ok(),
				}
			};
			if let Some(rest) = lower.strip_prefix("you have ")
				&& let Some(count) = rest.strip_suffix(" or fewer cards in your hand")
			{
				return Some(Condition::at_most(Count::CardsInHand, number(count)?));
			}
			if let Some(rest) = lower.strip_prefix("you have ")
				&& let Some(count) = rest.strip_suffix(" or more other units in your base")
			{
				return Some(Condition::at_least(Count::OtherUnitsInBase, number(count)?));
			}
			// "you control another Mech": one capitalized tag, printed.
			if let Some(tag) = text.strip_prefix("you control another ")
				&& !tag.contains(' ')
				&& tag.starts_with(char::is_uppercase)
			{
				return Some(Check::AnotherTag { tag: tag.into() }.into());
			}
			if let Some(count) = lower
				.strip_prefix("you have ")
				.and_then(|rest| rest.strip_suffix("+ runes"))
			{
				return Some(Condition::at_least(Count::Runes, count.parse().ok()?));
			}
			if let Some(rest) = lower.strip_prefix("your other units have total might ") {
				let min = rest.strip_suffix(" or more")?.parse().ok()?;
				return Some(Check::OtherMight { min }.into());
			}
			let controlled = lower.strip_prefix("you control ")?;
			if let Some(count) = controlled.strip_suffix(" or fewer runes") {
				return Some(Condition::at_most(Count::Runes, number(count)?));
			}
			if let Some((count, kind)) = controlled.split_once(" or more ") {
				let min = number(count)?;
				let count = match kind {
					"other gear" => Count::OtherGear,
					"gear" => Count::Gear,
					"runes" => Count::Runes,
					// "[Mighty] units here": 5 Might or more, at the source's battlefield.
					"[mighty] units here" => Count::MightyUnitsHere,
					_ => return None,
				};
				return Some(Condition::at_least(count, min));
			}
			// "you control a Poro": one capitalized tag.
			let rest = text.get("you control ".len()..)?;
			let tag = rest
				.strip_prefix("a ")
				.or_else(|| rest.strip_prefix("an "))?;
			if tag.contains(' ') || !tag.starts_with(char::is_uppercase) {
				return None;
			}
			Check::Tag { tag: tag.into() }.into()
		}
	})
}

/// The conditions of a "While …" clause (lowercase), checked for the aura's source. None that
/// read Might ("Mighty"): the aura would change what it reads.
pub(super) fn while_conditions(clause: &str) -> Option<Vec<Condition>> {
	let me = Subject::Me;
	Some(match clause {
		"i'm attacking or defending alone" => vec![
			Check::InCombat { who: me }.into(),
			Check::Alone { who: me }.into(),
		],
		"i'm attacking or defending" | "i'm in combat" => vec![Check::InCombat { who: me }.into()],
		// rules: pair.
		"i'm at a battlefield with exactly one other unit you control" => {
			vec![Check::Paired { who: me }.into()]
		}
		"i'm attacking with another unit" => vec![
			Check::InCombat { who: me }.into(),
			!Check::Defending { who: me },
			!Check::Alone { who: me },
		],
		"i'm buffed" => vec![Check::Buffed { who: me }.into()],
		"i'm at a battlefield" => vec![
			Check::AtBattlefield {
				who: me,
				controlled: false,
			}
			.into(),
		],
		"i'm [empowered]" => vec![Check::Empowered { who: me }.into()],
		"there's a stunned enemy unit here" => vec![Check::StunnedEnemyHere.into()],
		_ if clause.starts_with("there's a friendly ") => vec![Condition::at_least(
			Count::Objects(counted_objects(clause.strip_prefix("there's a ")?)?),
			1,
		)],
		// Its base too (rules: target.here-base).
		"you have another unit here" => vec![!Check::Alone { who: me }],
		_ => {
			// "you have 8+ runes", "you control 7 or more runes".
			let count = clause
				.strip_prefix("you have ")
				.or_else(|| clause.strip_prefix("you control "))?
				.strip_suffix(" runes")?;
			let count = count
				.strip_suffix('+')
				.or_else(|| count.strip_suffix(" or more"))?;
			vec![Condition::at_least(Count::Runes, count.parse().ok()?)]
		}
	})
}
