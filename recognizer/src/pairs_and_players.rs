//! Two targets in one sentence, "each player", a chosen player, revealed hands and Show Off.

use super::*;

/// Spells that choose two units: "Choose a friendly unit and an enemy unit. They deal damage
/// equal to their Mights to each other.", "Give a friendly unit +3 Might this turn. Then choose
/// an enemy unit. They deal …", "Return a friendly unit and an enemy unit to their owners'
/// hands.", "Give two friendly units each +1 Might this turn.", "Deal 6 to each of up to two
/// units."; and "Choose an enemy unit at a battlefield. We deal damage equal to our Mights to
/// each other." (the source and one target).
pub(super) fn parse_pair(phrase: &str) -> Option<Effect> {
	const THEY: &str = "they deal damage equal to their mights to each other";
	const WE: &str = "we deal damage equal to our mights to each other";
	let lower = phrase.to_ascii_lowercase();
	let sentences: Vec<&str> = lower
		.split(". ")
		.map(|sentence| sentence.trim().trim_end_matches('.'))
		.collect();
	match sentences.as_slice() {
		// "Choose a friendly unit and a spell. Counter that spell and give that unit +Might equal
		// to that spell's Energy cost this turn." (the spell is chosen first, then the unit).
		[chosen, counter]
			if *counter
				== "counter that spell and give that unit +might equal to that spell's energy cost this turn" =>
		{
			let unit = chosen_kind(
				chosen
					.strip_prefix("choose ")?
					.strip_suffix(" and a spell")?,
			)?;
			return Some(Effect::Then {
				steps: vec![
					Effect::Counter {
						target: TargetKind::ANY_SPELL,
						to_hand: false,
						unless_pays: 0,
						chooses: None,
					},
					Effect::MightFrom {
						from: TargetKind::IT,
						value: ShownValue::Energy,
						target: unit,
					},
				],
			});
		}
		// "Choose an equipped friendly unit. It deals damage equal to its Might to an enemy unit.
		// Then detach an Equipment from it."
		[chosen, deals, rest @ ..]
			if deals.starts_with("it deals damage equal to its might to ")
				&& (rest.is_empty() || rest == ["then detach an equipment from it"]) =>
		{
			let chosen = chosen.strip_prefix("choose ")?;
			let (chosen, equipped) = match chosen.replacen(" equipped ", " ", 1) {
				plain if plain != chosen => (plain, true),
				plain => (plain, false),
			};
			let unit = chosen_kind(&chosen)?;
			let victim =
				parse_target(deals.strip_prefix("it deals damage equal to its might to ")?)?;
			let deal = Effect::Deal {
				amount: Amount::MightOf { might_of: unit },
				target: victim,
			};
			let deal = if equipped {
				Effect::Where {
					filter: TargetFilter {
						equipped: true,
						..TargetFilter::NONE
					},
					effect: Box::new(deal),
				}
			} else {
				deal
			};
			if rest.is_empty() {
				return Some(deal);
			}
			return Some(Effect::Then {
				steps: vec![
					deal,
					Effect::Detach {
						to_me: false,
						target: TargetKind::FIRST,
						may: false,
					},
				],
			});
		}
		[chosen, we] if *we == WE => {
			let kind = chosen_kind(chosen.strip_prefix("choose ")?)?;
			return Some(Effect::Trade {
				target: TargetKind::ME,
				other: kind,
			});
		}
		[chosen, they] if *they == THEY => {
			let (first, second) = chosen_pair(chosen.strip_prefix("choose ")?)?;
			return Some(Effect::Trade {
				target: first,
				other: second,
			});
		}
		// "If you paid the additional cost, give the friendly unit +2 Might this turn."
		[chosen, paid, they] if *they == THEY && paid.starts_with("if you paid") => {
			let (first, second) = chosen_pair(chosen.strip_prefix("choose ")?)?;
			let amount = paid
				.strip_prefix("if you paid the additional cost, give the friendly unit +")?
				.strip_suffix(" might this turn")?;
			if first != TargetKind::FRIENDLY_UNIT {
				return None;
			}
			return Some(Effect::Then {
				steps: vec![
					Effect::If {
						condition: Check::PaidAdditional.into(),
						effect: Box::new(Effect::Might {
							amount: amount.parse::<u32>().ok()? as i32,
							target: TargetKind::IT,
							minimum: 0,
						}),
						otherwise: None,
					},
					Effect::Trade {
						target: first,
						other: second,
					},
				],
			});
		}
		[first, chosen, they] if *they == THEY => {
			let effect = parse_one(first)?;
			effect.target()?;
			let other = chosen_kind(chosen.strip_prefix("then choose ")?)?;
			return Some(Effect::Then {
				steps: vec![
					effect,
					Effect::Trade {
						target: TargetKind::IT,
						other,
					},
				],
			});
		}
		[_] => {}
		_ => return None,
	}
	// "Stun a friendly unit and an enemy unit at the same battlefield." (rules:
	// target.same-battlefield)
	if let Some(rest) = lower
		.trim_end_matches('.')
		.strip_prefix("stun ")
		.and_then(|rest| rest.strip_suffix(" at the same battlefield"))
	{
		let (first, second) = chosen_pair(rest)?;
		let at = |kind: TargetKind| TargetKind {
			place: TargetPlace::Battlefield,
			..kind
		};
		return Some(Effect::SameBattlefield {
			effect: Box::new(Effect::Then {
				steps: vec![
					Effect::Stun { target: at(first) },
					Effect::Stun { target: at(second) },
				],
			}),
		});
	}
	// "Return a friendly unit and an enemy unit to their owners' hands."
	if let Some(rest) = lower
		.strip_prefix("return ")
		.and_then(|rest| rest.strip_suffix(" to their owners' hands"))
	{
		let (first, second) = chosen_pair(rest)?;
		return Some(Effect::Then {
			steps: vec![Effect::bounce(first), Effect::bounce(second)],
		});
	}
	// "Give two friendly units each +1 Might this turn."
	if let Some(rest) = lower.strip_prefix("give two ") {
		let (who, amount) = rest.split_once(" each +")?;
		let amount = amount
			.strip_suffix(" might this turn")?
			.parse::<u32>()
			.ok()?;
		let (first, second) = chosen_pair(&format!("two {who}"))?;
		return Some(Effect::Then {
			steps: [first, second]
				.into_iter()
				.map(|target| Effect::Might {
					amount: amount as i32,
					target,
					minimum: 0,
				})
				.collect(),
		});
	}
	// "Deal 6 to each of up to two units." (rule 355.13: "up to" may choose fewer).
	if let Some(rest) = lower.strip_prefix("deal ") {
		let (amount, who) = rest.split_once(" to each of up to two ")?;
		let amount = amount.parse().ok()?;
		let (first, second) = chosen_pair(&format!("two {who}"))?;
		return Some(Effect::Then {
			steps: [first, second]
				.into_iter()
				.map(|target| Effect::May {
					effect: Box::new(Effect::Deal {
						amount: Amount::Fixed(amount),
						target,
					}),
				})
				.collect(),
		});
	}
	None
}

/// "Each player kills one of their units.", "Each player draws 1.", "each player must kill one of
/// their units" (rules: effect.each-player): the instruction as each player says it ("one of
/// their units": a friendly unit, chosen by that player as it resolves). One target at most,
/// never an enemy's.
pub(super) fn each_player(phrase: &str) -> Option<Effect> {
	let lower = phrase.to_ascii_lowercase();
	// "Starting with the next player, each player may return a unit to its owner's hand.": any
	// unit, each player in turn from the next one, each may decline.
	if let Some(rest) = lower
		.trim_end_matches('.')
		.strip_prefix("starting with the next player, each player may ")
	{
		let effect = parse_one(rest)?;
		return (effect.slots().len() == 1 && !refers_back(&effect)).then(|| Effect::EachPlayer {
			effect: Box::new(Effect::May {
				effect: Box::new(effect),
			}),
			from_next: true,
			opponents: false,
		});
	}
	let rest = lower.trim_end_matches('.').strip_prefix("each player ")?;
	let text = match rest.strip_prefix("must ") {
		Some(rest) => rest.to_string(),
		None => {
			let (verb, rest) = rest.split_once(' ')?;
			format!("{} {rest}", verb.strip_suffix('s')?)
		}
	};
	let text = text
		.replace("one of their units", "a friendly unit")
		.replace("one of their gear", "a friendly gear")
		.replace("discard their hand", "discard your hand")
		.replace(", then draws ", ", then draw ");
	if text.contains("their") || text.contains(". ") {
		return None;
	}
	let effect = parse_one(&text).or_else(|| parse_sequence(&text, &[", then "], false))?;
	let slots = effect.slots();
	let friendly = slots.iter().all(|slot| slot.kind.whose == Side::Friendly);
	(slots.len() <= 1 && friendly && !refers_back(&effect)).then(|| Effect::EachPlayer {
		effect: Box::new(effect),
		from_next: false,
		opponents: false,
	})
}

/// "Choose an opponent. They score 1 point.", "choose a player. They [Burn 1].", "Choose an
/// opponent. You and that player each draw 1." (rule 355.3): what "they" do chooses nothing.
pub(super) fn chosen_player(phrase: &str) -> Option<Effect> {
	let lower = phrase.to_ascii_lowercase();
	let rest = lower.strip_prefix("choose ")?;
	let (side, rest) = match rest.strip_prefix("an opponent. ") {
		Some(rest) => (Side::Enemy, rest),
		None => (Side::Any, rest.strip_prefix("a player. ")?),
	};
	let theirs = |text: &str| {
		let effect = parse_one(same_span(&lower, text, phrase))?;
		(effect.slots().is_empty() && !refers_back(&effect)).then(|| Effect::ChosenPlayer {
			side,
			effect: Box::new(effect),
		})
	};
	if let Some(both) = rest.strip_prefix("you and that player each ") {
		let mine = parse_one(same_span(&lower, both, phrase))?;
		return Some(Effect::Then {
			steps: vec![mine, theirs(both)?],
		});
	}
	if let Some((reveal, after)) = reveal_hand(rest) {
		let theirs = Effect::ChosenPlayer {
			side,
			effect: Box::new(reveal),
		};
		return Some(match after {
			None => theirs,
			Some(after) => Effect::Then {
				steps: vec![theirs, parse_one(same_span(&lower, after, phrase))?],
			},
		});
	}
	// One sentence only: "They reveal their hand. …" is more than this reads.
	let they = rest.strip_prefix("they ")?;
	if they.contains(". ") {
		return None;
	}
	theirs(they)
}

/// "They reveal their hand. Choose a non-unit card from it, and recycle that card.", "They
/// reveal their hand and you choose a Mind ([Mind]) card from it. They recycle that card.",
/// "They reveal their hand. Choose a card from it, and they discard that card.", "They reveal
/// their hand. You can look at their facedown cards this turn." (lowercase, after "choose an
/// opponent. "; rules: effect.reveal-hand, effect.look-facedown): what "they" do, and the
/// controller's own instruction that follows ("Gain 1 XP.").
pub(super) fn reveal_hand(rest: &str) -> Option<(Effect, Option<&str>)> {
	let rest = rest.trim().trim_end_matches('.');
	let rest = rest.strip_prefix("they reveal their hand")?;
	let reveal = |what, filter, take| Effect::RevealHand {
		again: false,
		what,
		filter,
		may: false,
		take,
	};
	if let Some(after) = rest.strip_prefix(". you can look at their facedown cards this turn") {
		let after = match after {
			"" => None,
			after => Some(after.strip_prefix(". ")?),
		};
		let look = Effect::Then {
			steps: vec![reveal(None, None, None), Effect::LookFacedown],
		};
		return Some((look, after));
	}
	let (pick, then) = match rest.strip_prefix(". choose ") {
		Some(pick) => pick.split_once(" from it, and ")?,
		None => rest
			.strip_prefix(" and you choose ")?
			.split_once(" from it. they ")?,
	};
	let take = match then {
		"recycle that card" => DigTake::Recycle,
		"they discard that card" | "discard that card" => DigTake::Discard,
		_ => return None,
	};
	let kind = match pick {
		"a card" => "",
		_ => pick.strip_prefix("a ")?.strip_suffix(" card")?,
	};
	let (what, filter) = match kind {
		"" => (None, None),
		"non-unit" => (
			None,
			Some(TargetFilter {
				not_type: Some(CardType::Unit),
				..TargetFilter::NONE
			}),
		),
		// "a mind ([mind]) card": the domain, named then shown.
		_ => {
			let (name, _) = kind.split_once(" (")?;
			let mut letters = name.chars();
			let first = letters.next()?.to_ascii_uppercase();
			let domain = domain(&format!("{first}{}", letters.as_str()))?;
			(
				None,
				Some(TargetFilter {
					domain: Some(domain),
					..TargetFilter::NONE
				}),
			)
		}
	};
	Some((reveal(what, filter, Some(take)), None))
}

/// "a card.", "a unit.", "a gear.", "a card with [Hidden].", "a card with Energy cost {7} or
/// more." after "[Show Off] " (a reminder in parentheses may follow; rules: keyword.show-off).
pub(super) fn show_off(text: &str) -> Option<ShowOff> {
	let text = text.split(" (").next()?.trim().trim_end_matches('.');
	let lower = text.to_ascii_lowercase();
	let kind = lower.strip_prefix("a ")?;
	if let Some(kind) = kind.strip_suffix(" with [hidden]") {
		let (what, _) = dig_kind(kind)?;
		return Some(ShowOff {
			what,
			filter: Some(TargetFilter {
				keyword: Some(Keyword::Hidden),
				..TargetFilter::NONE
			}),
		});
	}
	// "[Show Off] a Mech.": a card with that tag.
	if dig_kind(kind).is_none()
		&& let Some(tag) = text.strip_prefix("a ")
		&& tag.chars().next().is_some_and(char::is_uppercase)
		&& !tag.contains(' ')
		&& let Some(filter) = tag_filter(tag)
	{
		return Some(ShowOff {
			what: None,
			filter: Some(filter),
		});
	}
	let (what, filter) = dig_kind(kind)?;
	Some(ShowOff { what, filter })
}
