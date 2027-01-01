//! One instruction (`parse_single`): the verbs a sentence starts with.

use super::*;

/// One instruction on at most one chosen unit.
pub(super) fn parse_single(phrase: &str) -> Option<Effect> {
	let phrase = phrase.trim().trim_end_matches('.').trim();
	let lower = phrase
		.to_ascii_lowercase()
		.replace("[stun]", "stun")
		.replace("[buff]", "buff");
	let lower = lower.as_str();
	one_of_a_kind(phrase, lower)
		.or_else(|| counted_or_filtered(lower))
		.or_else(|| state_this_turn(lower))
		.or_else(|| move_or_counter(lower))
		.or_else(|| leaves_the_board(lower))
		.or_else(|| board_change(lower))
		.or_else(|| damage_draw_stun(lower))
		.or_else(|| might_or_keyword(lower))
		.or_else(|| resource(phrase, lower))
}

/// "a unit", "another enemy unit here", "a unit you control at a battlefield", "me", "it".
fn chosen_unit(text: &str) -> Option<TargetKind> {
	parse_target(text).filter(|kind| {
		matches!(
			kind.what,
			Chooses::Unit | Chooses::Source | Chooses::Earlier
		)
	})
}

/// Only killing, readying, disempowering, returning to hand and giving [Temporary] choose
/// gear.
fn chosen_gear(text: &str) -> Option<TargetKind> {
	parse_target(text).filter(|kind| matches!(kind.what, Chooses::Gear | Chooses::UnitOrGear))
}

/// Wordings with a block of their own: tags, Empower, Predict, a swap with a Shadow Clone.
fn one_of_a_kind(phrase: &str, lower: &str) -> Option<Effect> {
	// "Move a friendly gear with [Deploy] to a battlefield." (rules: keyword.deploy)
	if lower == "move a friendly gear with [deploy] to a battlefield" {
		return Some(Effect::Where {
			filter: TargetFilter {
				keyword: Some(Keyword::Deploy),
				..TargetFilter::NONE
			},
			effect: Box::new(Effect::Move {
				target: TargetKind::FRIENDLY_GEAR,
				to: MoveTo::Battlefield,
			}),
		});
	}
	// "Ready another friendly Mech.": a unit with that printed tag (rules: tag).
	if let Some((head, tag)) = phrase.rsplit_once(" friendly ")
		&& tag
			.chars()
			.next()
			.is_some_and(|letter| letter.is_ascii_uppercase())
		&& tag.chars().all(|letter| letter.is_ascii_alphabetic())
		&& domain(tag).is_none()
		&& card_type(tag).is_none()
	{
		return Some(Effect::Where {
			filter: tag_filter(tag)?,
			effect: Box::new(parse_single(&format!("{head} friendly unit"))?),
		});
	}
	// "Give a unit at a battlefield or a gear [Temporary].": a unit or gear, the unit at a
	// battlefield.
	if let Some(at) = phrase.find(" a unit at a battlefield or a gear") {
		let plain = format!(
			"{} a unit or gear{}",
			&phrase[..at],
			&phrase[at + " a unit at a battlefield or a gear".len()..]
		);
		return Some(Effect::Where {
			filter: TargetFilter {
				units_at_battlefield: true,
				..TargetFilter::NONE
			},
			effect: Box::new(parse_single(&plain)?),
		});
	}
	// "If it's an Equipment, you may detach it." (rules: attachment.detach)
	if lower == "if it's an equipment, you may detach it" {
		return Some(Effect::If {
			condition: Check::Kind {
				who: Subject::It,
				what: Chooses::Equipment,
			}
			.into(),
			effect: Box::new(Effect::Detach {
				to_me: false,
				target: TargetKind::IT,
				may: true,
			}),
			otherwise: None,
		});
	}
	// "Buffs give an additional +1 Might to friendly units this turn." (rules: buff)
	if let Some(amount) = lower
		.strip_prefix("buffs give an additional +")
		.and_then(|rest| rest.strip_suffix(" might to friendly units this turn"))
	{
		return Some(Effect::BuffsGiveMore {
			amount: amount.parse().ok()?,
		});
	}
	// "[Predict] equal to its Power cost" (of the card shown off; rules: keyword.show-off).
	if lower == "[predict] equal to its power cost" {
		return Some(Effect::Predict {
			count: Amount::Shown {
				shown: ShownValue::Power,
			},
		});
	}
	// "Move me and a Shadow Clone you control to each other's locations." (rules: move.swap).
	if lower == "move me and a shadow clone you control to each other's locations" {
		return Some(Effect::Where {
			filter: TargetFilter {
				tag: Tag::new("Shadow Clone"),
				..TargetFilter::NONE
			},
			effect: Box::new(Effect::SwapPlaces {
				target: TargetKind::OTHER_FRIENDLY_UNIT,
				other: None,
				either: None,
			}),
		});
	}
	// "Give me +2 Might and [Ganking] this turn.": the Might, then the keyword, for the same one.
	if let Some(rest) = lower.strip_prefix("give ")
		&& let Some((head, keywords)) = rest.split_once(" might and [")
		&& keywords.ends_with(" this turn")
		&& let Some((who, _)) = head.rsplit_once(" +")
	{
		let again = if who == "me" { "me" } else { "it" };
		return Some(Effect::Then {
			steps: vec![
				parse_single(&format!("give {head} might this turn"))?,
				parse_single(&format!("give {again} [{keywords}"))?,
			],
		});
	}
	// "Empower me." (rules: keyword.empower).
	if lower == "empower me" {
		return Some(Effect::Empower {
			target: TargetKind::ME,
		});
	}
	// "Empower another gear.", "Empower a unit."
	if let Some(target) = lower.strip_prefix("empower ").and_then(parse_target) {
		return Some(Effect::Empower { target });
	}
	// "Recycle me to ready your runes." (a Deathknell: from the trash).
	if let Some(rest) = lower.strip_prefix("recycle me to ") {
		return Some(Effect::IfYouDo {
			cost: true,
			action: Box::new(Effect::Put {
				target: TargetKind::ME,
				to: PutTo::DeckBottom,
			}),
			effect: Box::new(parse_single(rest)?),
		});
	}
	// "[Predict]." (look at the top card of your Main Deck; you may recycle it).
	if lower == "[predict]" || lower == "predict" {
		return Some(Effect::Predict {
			count: Amount::Fixed(1),
		});
	}
	// "[Predict 2]" (look at the top 2 cards, recycle any of them).
	if let Some(count) = lower
		.strip_prefix("[predict ")
		.and_then(|rest| rest.strip_suffix(']'))
		.and_then(|count| count.parse::<u32>().ok())
	{
		return Some(Effect::Predict {
			count: Amount::Fixed(count),
		});
	}
	None
}

/// A play, "for each", Burn, points, and an instruction with a filter on its target.
fn counted_or_filtered(lower: &str) -> Option<Effect> {
	if let Some(effect) = parse_play(lower) {
		return Some(effect);
	}
	// "Draw 1 for each of your [Mighty] units.": an instruction without a target, repeated.
	if let Some((head, counted)) = lower.split_once(" for each ")
		&& let Some(per) = parse_count(counted)
		&& let Some(effect) = parse_single(head).filter(|effect| effect.kinds().is_empty())
	{
		return Some(Effect::Times {
			count: Amount::Count(per),
			effect: Box::new(effect),
		});
	}
	// "Put the top 2 cards of your Main Deck into your trash." (rules: effect.burn).
	if let Some(count) = lower
		.strip_prefix("put the top ")
		.and_then(|rest| rest.strip_suffix(" cards of your main deck into your trash"))
	{
		let count = match count {
			"2" | "two" => 2,
			"3" | "three" => 3,
			"4" | "four" => 4,
			"5" | "five" => 5,
			_ => return None,
		};
		return Some(Effect::Burn { unit: None, count });
	}
	if lower == "put the top card of your main deck into your trash" {
		return Some(Effect::Burn {
			unit: None,
			count: 1,
		});
	}
	// "[Burn 2]." (the top 2 cards of your Main Deck into your trash).
	if let Some(count) = lower
		.strip_prefix("[burn ")
		.and_then(|rest| rest.strip_suffix(']'))
	{
		return Some(Effect::Burn {
			unit: None,
			count: count.parse().ok()?,
		});
	}
	// "You score 1 point.", "Score 1 point."
	if let Some(points) = lower
		.strip_prefix("you score ")
		.or_else(|| lower.strip_prefix("score "))
		.and_then(|rest| {
			rest.strip_suffix(" points")
				.or_else(|| rest.strip_suffix(" point"))
		}) {
		return Some(Effect::Score {
			points: points.parse().ok()?,
		});
	}
	// "Kill a unit at a battlefield with 3 Might or less.", "Deal 4 to an enemy Calm unit."
	if let Some((plain, filter)) = strip_filter(lower) {
		let effect = parse_single(&plain)?;
		effect.target()?;
		return Some(Effect::Where {
			filter,
			effect: Box::new(effect),
		});
	}
	None
}

/// What a unit is or may not do this turn: its base Might, damage prevented, no move, not chosen.
fn state_this_turn(lower: &str) -> Option<Effect> {
	// "Choose a unit. Its base Might becomes 5 this turn." (rules: effect.base-might), "Choose a
	// unit. Prevent the next 7 damage that would be dealt to it this turn." (rules:
	// damage.prevent).
	if let Some((who, rest)) = lower
		.strip_prefix("choose ")
		.and_then(|rest| rest.split_once(". "))
		&& let Some(kind) = chosen_unit(who)
	{
		if let Some(amount) = rest
			.strip_prefix("its base might becomes ")
			.and_then(|rest| rest.strip_suffix(" this turn"))
			.and_then(|amount| amount.parse().ok())
		{
			return Some(Effect::BaseMight {
				amount: Amount::Fixed(amount),
				target: kind,
			});
		}
		if let Some(amount) = rest
			.strip_prefix("prevent the next ")
			.and_then(|rest| rest.strip_suffix(" damage that would be dealt to it this turn"))
			.and_then(|amount| amount.parse().ok())
		{
			return Some(Effect::Prevent {
				amount,
				target: kind,
			});
		}
	}
	// "Have another unit's base Might become 4 this turn." (rules: effect.base-might).
	if let Some((who, amount)) = lower
		.strip_prefix("have ")
		.and_then(|rest| rest.strip_suffix(" this turn"))
		.and_then(|rest| rest.split_once("'s base might become "))
		&& let Some(kind) = chosen_unit(who)
		&& let Ok(amount) = amount.parse()
	{
		return Some(Effect::BaseMight {
			amount: Amount::Fixed(amount),
			target: kind,
		});
	}
	// "They can't move it this turn.", "It can't move this turn.", "I can't move this turn."
	if let Some(who) = lower
		.strip_prefix("they can't move ")
		.and_then(|rest| rest.strip_suffix(" this turn"))
		.or_else(|| lower.strip_suffix(" can't move this turn"))
	{
		return Some(Effect::GiveKeywords {
			mine: false,
			activated: Vec::new(),
			amount: None,
			keywords: Vec::new(),
			target: match who {
				"i" => TargetKind::ME,
				_ => chosen_unit(who)?,
			},
			lasting: false,
			cost_changes: Vec::new(),
			prohibitions: vec![Prohibition::me(Act::Move)],
			triggers: Vec::new(),
		});
	}
	// "It can't be chosen by enemy spells and abilities this turn."
	if let Some(who) =
		lower.strip_suffix(" can't be chosen by enemy spells and abilities this turn")
	{
		return Some(Effect::GiveKeywords {
			mine: false,
			activated: Vec::new(),
			amount: None,
			keywords: Vec::new(),
			target: chosen_unit(who)?,
			lasting: false,
			cost_changes: Vec::new(),
			prohibitions: vec![Prohibition::me(Act::BeChosen)],
			triggers: Vec::new(),
		});
	}
	None
}

/// "Move …" and "Counter …".
fn move_or_counter(lower: &str) -> Option<Effect> {
	// "Move an enemy unit." (destination chosen as it is played), "… to its base", "… to that
	// battlefield" / "… to here" (the source's battlefield).
	if let Some(rest) = lower.strip_prefix("move ") {
		let (who, to) = if let Some(who) = rest
			.strip_suffix(" to its base")
			.or_else(|| rest.strip_suffix(" to base"))
			.or_else(|| rest.strip_suffix(" to its owner's base"))
			.or_else(|| rest.strip_suffix(" to your base"))
		{
			(who, MoveTo::Base)
		} else if let Some(who) = rest.strip_suffix(" to or from your base") {
			(who, MoveTo::ToOrFromBase)
		} else if let Some(who) = rest.strip_suffix(" to an occupied enemy battlefield") {
			// rules: battlefield.enemy.
			(who, MoveTo::Enemy)
		} else if let Some(who) =
			rest.strip_suffix(" to a location where there's a unit with the same controller")
		{
			(who, MoveTo::WithAllies)
		} else if let Some(who) = rest
			.strip_suffix(" to that battlefield")
			.or_else(|| rest.strip_suffix(" to here"))
			.or_else(|| rest.strip_suffix(" to my battlefield"))
			.or_else(|| rest.strip_suffix(" to this battlefield"))
		{
			(who, MoveTo::Here)
		} else {
			(rest, MoveTo::Chosen)
		};
		// "an exhausted friendly unit from a battlefield": only exhausted ones (Kha'Zix,
		// Voidreaver).
		let (who, exhausted) = match who.strip_prefix("an exhausted ") {
			Some(rest) => (format!("a {rest}"), true),
			None => (who.to_string(), false),
		};
		// "a unit from a battlefield" is "a unit at a battlefield".
		let kind = match who.strip_suffix(" from a battlefield") {
			Some(who) => chosen_unit(&format!("{who} at a battlefield")),
			None => chosen_unit(&who),
		};
		let effect = Effect::Move { target: kind?, to };
		if exhausted {
			return Some(Effect::Where {
				filter: TargetFilter {
					exhausted: Some(true),
					..TargetFilter::NONE
				},
				effect: Box::new(effect),
			});
		}
		return Some(effect);
	}
	// "Counter a spell [that costs no more than {4}[ and no more than [A]]]", "… with Power cost
	// [A][A] or more".
	// "Counter a spell. Return it to its owner's hand instead of putting it in their trash."
	if let Some(rest) = lower.strip_prefix("counter ") {
		let (rest, to_hand) = match rest
			.strip_suffix(". return it to its owner's hand instead of putting it in their trash")
		{
			Some(rest) => (rest, true),
			None => (rest, false),
		};
		// "… unless its controller pays {2}" (rules: counter.unless).
		let (rest, unless_pays) = match rest
			.split_once(" unless its controller pays {")
			.and_then(|(rest, energy)| Some((rest, energy.strip_suffix('}')?.parse().ok()?)))
		{
			Some((rest, energy)) => (rest, energy),
			None => (rest, 0),
		};
		let (who, filter) = spell_filter(rest)?;
		let effect = Effect::Counter {
			target: match who {
				"a spell" => TargetKind::ANY_SPELL,
				"an enemy spell" => TargetKind::ENEMY_SPELL,
				"an enemy spell or ability that chooses a friendly unit or gear" => {
					TargetKind::ENEMY_SPELL_OR_ABILITY_ON_FRIENDLY
				}
				_ => return None,
			},
			to_hand,
			unless_pays,
			chooses: None,
		};
		if filter == TargetFilter::default() {
			return Some(effect);
		}
		return Some(Effect::Where {
			filter,
			effect: Box::new(effect),
		});
	}
	None
}

/// Recycle, banish, kill, disempower.
fn leaves_the_board(lower: &str) -> Option<Effect> {
	// "Recycle 3 from your trash.": that many cards of it, each chosen.
	if let Some(count) = lower
		.strip_prefix("recycle ")
		.and_then(|rest| rest.strip_suffix(" from your trash"))
		.and_then(|count| count.parse::<u32>().ok())
		&& (2..=5).contains(&count)
	{
		return Some(Effect::Times {
			count: Amount::Fixed(count),
			effect: Box::new(Effect::Put {
				target: TargetKind::new(Chooses::Card, Side::Friendly, TargetPlace::Trash, false),
				to: PutTo::DeckBottom,
			}),
		});
	}
	// "Banish a unit.", "Banish this.", "Banish a unit from your trash.", "Recycle me."
	for (verb, to) in [
		("banish ", PutTo::Banishment),
		("recycle ", PutTo::DeckBottom),
	] {
		if let Some(rest) = lower.strip_prefix(verb) {
			let target = match rest {
				"this" | "me" => TargetKind::ME,
				"a unit from your trash" => TargetKind::TRASH_UNIT,
				"a gear from your trash" => TargetKind::TRASH_GEAR,
				"a spell from your trash" => TargetKind::TRASH_SPELL,
				"a unit or gear from your trash" => TargetKind::TRASH_UNIT_OR_GEAR,
				// "Recycle up to 4 cards from trashes." (one at a time, under `up_to`).
				"a card from a trash" => {
					TargetKind::new(Chooses::Card, Side::Any, TargetPlace::Trash, false)
				}
				_ => chosen_unit(rest).or_else(|| chosen_gear(rest))?,
			};
			return Some(Effect::Put { target, to });
		}
	}
	// Deathgrip, as errata'd: "Kill a friendly unit. If you do, give +Might equal to its Might to
	// another friendly unit this turn." (rules: effect.might-of, effect.if-you-do)
	if let Some(rest) = lower.strip_prefix("kill ")
		&& let Some((victim, rest)) =
			rest.split_once(". if you do, give +might equal to its might to ")
	{
		let who = rest.strip_suffix(" this turn")?;
		return Some(Effect::IfYouDo {
			cost: false,
			action: Box::new(Effect::Kill {
				target: chosen_unit(victim)?,
			}),
			// "Another": not the unit killed (targets are distinct), not "other than me".
			effect: Box::new(Effect::DoubleMight {
				target: TargetKind {
					other: false,
					..chosen_unit(who)?
				},
				of: Some(TargetKind::IT),
			}),
		});
	}
	if let Some(rest) = lower.strip_prefix("kill ") {
		return Some(Effect::Kill {
			target: chosen_unit(rest).or_else(|| chosen_gear(rest))?,
		});
	}
	if let Some(rest) = lower.strip_prefix("disempower ") {
		return Some(Effect::Disempower {
			target: chosen_unit(rest).or_else(|| chosen_gear(rest))?,
		});
	}
	None
}

/// Winning, an extra turn, ready, buff, channel, return to hand, attach, recall.
fn board_change(lower: &str) -> Option<Effect> {
	// "Take a turn after this one." (rules: turn.extra).
	if lower == "you win the game" {
		return Some(Effect::WinGame);
	}
	if lower == "take a turn after this one" {
		return Some(Effect::ExtraTurn);
	}
	// "Ready 2 runes", "ready up to 2 runes", "ready your runes" (rules: effect.ready-runes).
	if lower == "ready your runes" {
		return Some(Effect::ReadyRunes {
			up_to: false,
			count: None,
			domains: Vec::new(),
		});
	}
	if let Some(count) = lower
		.strip_prefix("ready ")
		.map(|rest| rest.strip_prefix("up to ").unwrap_or(rest))
		.and_then(|rest| rest.strip_suffix(" runes").or(rest.strip_suffix(" rune")))
	{
		return Some(Effect::ReadyRunes {
			up_to: lower.starts_with("ready up to "),
			domains: Vec::new(),
			count: Some(match count {
				"a" | "one" => 1,
				"two" => 2,
				count => count.parse().ok()?,
			}),
		});
	}
	if let Some(rest) = lower.strip_prefix("ready ") {
		return Some(Effect::Ready {
			target: chosen_unit(rest).or_else(|| chosen_gear(rest))?,
		});
	}
	// "Buff a friendly unit." / "[Buff] me." (a +1 Might buff, not "+N Might this turn").
	if let Some(rest) = lower.strip_prefix("buff ") {
		// "Buff an exhausted friendly unit."
		if let Some(rest) = rest.strip_prefix("an exhausted ") {
			return Some(Effect::Where {
				filter: TargetFilter {
					exhausted: Some(true),
					..TargetFilter::NONE
				},
				effect: Box::new(Effect::GiveBuff {
					target: chosen_unit(&format!("a {rest}"))?,
				}),
			});
		}
		return Some(Effect::GiveBuff {
			target: chosen_unit(rest)?,
		});
	}
	// "Channel 1 rune exhausted." / "Channel 2 runes."
	if let Some(rest) = lower.strip_prefix("channel ") {
		let (rest, exhausted) = match rest.strip_suffix(" exhausted") {
			Some(rest) => (rest, true),
			None => (rest, false),
		};
		let count = rest
			.strip_suffix(" runes")
			.or_else(|| rest.strip_suffix(" rune"))?;
		return Some(Effect::Channel {
			count: count.parse().ok()?,
			exhausted,
		});
	}
	// "Return a unit at a battlefield to its owner's hand."
	if let Some(rest) = lower.strip_prefix("return ") {
		// "Return me to my owner's hand."
		if rest == "me to my owner's hand" {
			return Some(Effect::bounce(TargetKind::ME));
		}
		// "Return a unit from your trash to your hand."
		if let Some(what) = rest.strip_suffix(" from your trash to your hand") {
			return Some(Effect::bounce(match what {
				"a unit" => TargetKind::TRASH_UNIT,
				"a gear" => TargetKind::TRASH_GEAR,
				"a spell" => TargetKind::TRASH_SPELL,
				"a unit or gear" => TargetKind::TRASH_UNIT_OR_GEAR,
				_ => return None,
			}));
		}
		// "Return a gear to its owner's hand." too.
		let who = rest.strip_suffix(" to its owner's hand")?;
		return Some(Effect::bounce(
			chosen_unit(who).or_else(|| chosen_gear(who))?,
		));
	}
	// "When you play this from face down, attach it to a unit you control here.": the gear
	// itself ("it" in its own play trigger; rules: keyword.equip).
	if let Some(rest) = lower.strip_prefix("attach it to a unit you control") {
		let kind = chosen_unit(&format!("a unit you control{rest}"))?;
		return Some(Effect::Equip { target: kind });
	}
	// "Recall a friendly unit." (rules 457-458: not a move).
	if let Some(rest) = lower.strip_prefix("recall ") {
		return Some(Effect::recall(
			chosen_unit(rest.trim_end_matches(" exhausted").trim())
				.filter(|_| !rest.ends_with(" exhausted"))?,
		));
	}
	None
}

/// "Deal …", "Draw …", "Stun …".
fn damage_draw_stun(lower: &str) -> Option<Effect> {
	// "Discard 1. Deal its Energy cost as damage to a unit at a battlefield." (the card discarded;
	// rules: discard).
	if let Some(rest) = lower.strip_prefix("deal its energy cost as damage to ") {
		return Some(Effect::Deal {
			amount: Amount::Discarded {
				discarded: ShownValue::Energy,
			},
			target: chosen_unit(rest)?,
		});
	}
	// "Deal damage equal to that unit's Might to a unit." (the unit shown off; rules:
	// keyword.show-off).
	if let Some(rest) = lower.strip_prefix("deal damage equal to that unit's might to ") {
		return Some(Effect::Deal {
			amount: Amount::Shown {
				shown: ShownValue::Might,
			},
			target: chosen_unit(rest)?,
		});
	}
	// "Deal damage equal to my Might to an enemy unit here.", "It deals damage equal to its
	// Might to an enemy unit at a battlefield."
	for (prefix, from) in [
		("deal damage equal to my might to ", TargetKind::ME),
		("it deals damage equal to its might to ", TargetKind::IT),
	] {
		if let Some(rest) = lower.strip_prefix(prefix) {
			return Some(Effect::Deal {
				amount: Amount::MightOf { might_of: from },
				target: chosen_unit(rest)?,
			});
		}
	}
	// "deal damage equal to its [Shield] to an enemy unit" (Ntofo Strikes; rules:
	// keyword.value): the keyword's value on the unit the effect chose first.
	for (prefix, from) in [
		("deal damage equal to its [", TargetKind::FIRST),
		("deal damage equal to my [", TargetKind::ME),
	] {
		if let Some((name, rest)) = lower
			.strip_prefix(prefix)
			.and_then(|rest| rest.split_once("] to "))
			&& let Some(keyword) = Keyword::parse(name)
		{
			return Some(Effect::Deal {
				amount: Amount::KeywordOf {
					keyword_of: from,
					keyword,
				},
				target: chosen_unit(rest)?,
			});
		}
	}
	if let Some(rest) = lower.strip_prefix("deal ") {
		let (amount, rest) = rest.split_once(" to ")?;
		return Some(Effect::Deal {
			amount: Amount::Fixed(amount.parse().ok()?),
			target: chosen_unit(rest)?,
		});
	}
	if let Some(count) = lower.strip_prefix("draw ") {
		return Some(Effect::Draw {
			count: count.parse().ok()?,
		});
	}
	if let Some(rest) = lower.strip_prefix("stun ") {
		return Some(Effect::Stun {
			target: chosen_unit(rest)?,
		});
	}
	None
}

/// Might and keywords given, doubled or swapped, and a few fixed sentences.
fn might_or_keyword(lower: &str) -> Option<Effect> {
	if matches!(
		lower,
		"units you play this turn enter ready" | "friendly units enter ready this turn"
	) {
		return Some(Effect::UnitsEnterReady);
	}
	// "When you hold here, activate the conquer effects of units here." (rules:
	// trigger.conquer-effects).
	if lower == "activate the conquer effects of units here" {
		return Some(Effect::ConquerEffects);
	}
	match lower {
		"opponents can't play spells this turn" => {
			return Some(Effect::CantPlay {
				spells: true,
				who: Side::Enemy,
			});
		}
		"opponents can't play cards this turn" => {
			return Some(Effect::CantPlay {
				spells: false,
				who: Side::Enemy,
			});
		}
		_ => {}
	}
	if lower == "swap the mights of two units at the same battlefield this turn" {
		return Some(Effect::SwapMight {
			target: TargetKind::ANY_UNIT_AT_BATTLEFIELD,
		});
	}
	// "Double my Might this combat." (rules: effect.this-combat)
	if let Some(rest) = lower.strip_suffix(" this combat")
		&& rest.starts_with("double ")
	{
		return Some(Effect::ThisCombat {
			effect: Box::new(parse_single(&format!("{rest} this turn"))?),
		});
	}
	// "Double my Might this turn.", "Double a friendly unit's Might this turn."
	if let Some(who) = lower
		.strip_prefix("double ")
		.and_then(|rest| rest.strip_suffix(" might this turn"))
	{
		let target = match who {
			"my" => TargetKind::ME,
			"its" => TargetKind::IT,
			_ => chosen_unit(who.strip_suffix("'s")?)?,
		};
		return Some(Effect::DoubleMight { target, of: None });
	}
	if let Some(rest) = lower.strip_prefix("give ") {
		// "Give it [Temporary]." (for good: it dies at the start of its controller's turn).
		if let Some(who) = rest.strip_suffix(" [temporary]") {
			return Some(Effect::GiveKeywords {
				mine: false,
				activated: Vec::new(),
				amount: None,
				keywords: vec!["temporary".into()],
				target: chosen_unit(who).or_else(|| chosen_gear(who))?,
				lasting: true,
				cost_changes: Vec::new(),
				prohibitions: Vec::new(),
				triggers: Vec::new(),
			});
		}
		// "Give a unit [Assault 3] this turn." / "Give me [Ganking] this turn."
		if let Some((who, keywords)) = keywords_this_turn(rest) {
			return Some(Effect::GiveKeywords {
				mine: false,
				activated: Vec::new(),
				amount: None,
				keywords: turn_keywords(&format!("[{keywords}"))?,
				target: chosen_unit(who)?,
				lasting: false,
				cost_changes: Vec::new(),
				prohibitions: Vec::new(),
				triggers: Vec::new(),
			});
		}
		let (rest, minimum) = match rest.strip_suffix(MINIMUM_ONE) {
			Some(rest) => (rest, 1),
			None => (rest, 0),
		};
		let rest = rest.strip_suffix(" might this turn")?;
		if let Some((who, amount)) = rest.rsplit_once(" -") {
			return Some(Effect::Might {
				amount: -(amount.parse::<u32>().ok()? as i32),
				target: chosen_unit(who)?,
				minimum,
			});
		}
		if minimum > 0 {
			return None;
		}
		let (who, amount) = rest.rsplit_once(" +")?;
		return Some(Effect::Might {
			amount: amount.parse::<u32>().ok()? as i32,
			target: chosen_unit(who)?,
			minimum: 0,
		});
	}
	None
}

/// XP, discards, plays and [Add].
fn resource(phrase: &str, lower: &str) -> Option<Effect> {
	if let Some(rest) = lower.strip_prefix("gain ") {
		let amount = rest.strip_suffix(" xp")?;
		return Some(Effect::GainXp {
			amount: amount.parse().ok()?,
		});
	}
	// "Discard your hand": one card for each card in it (discards add up to one choice).
	if lower == "discard your hand" {
		return Some(Effect::Times {
			count: Amount::Count(Count::CardsInHand),
			effect: Box::new(Effect::Discard { count: 1 }),
		});
	}
	if let Some(rest) = lower.strip_prefix("discard ") {
		return Some(Effect::Discard {
			count: rest.parse().ok()?,
		});
	}
	if let Some(rest) = lower.strip_prefix("play ") {
		return parse_token(rest);
	}
	// "[Add] {1}" / "[Add] [Rainbow]": the original case is needed for the symbols.
	if let Some(rest) = phrase.strip_prefix("[Add] ") {
		// "[Add] {2}. Use only to play spells.", "[Add] [Rainbow]. Use only to play gear or use
		// gear abilities."
		let rest = rest.trim_end_matches('.');
		let (rest, only) = if let Some(rest) = rest.strip_suffix(". Use only to play spells") {
			(rest, Some(AddOnly::Spells))
		} else if let Some(rest) =
			rest.strip_suffix(". Use only to play gear or use gear abilities")
		{
			(rest, Some(AddOnly::Gear))
		} else if let Some(rest) = rest
			.strip_suffix(". Spend this Energy only to play units or activated abilities of units")
		{
			(rest, Some(AddOnly::Units))
		} else {
			(rest, None)
		};
		let cost = parse_cost(rest)?;
		// Gear-only Energy and unit-only Power are not printed.
		if (only == Some(AddOnly::Gear) && cost.energy > 0)
			|| (only == Some(AddOnly::Units) && !cost.power.is_empty())
		{
			return None;
		}
		return Some(Effect::Add {
			energy: cost.energy,
			power: cost.power,
			only,
		});
	}
	None
}
