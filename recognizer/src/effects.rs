//! Effect sentences: one effect, a sequence, "instead", replacements, "up to N".

use super::*;

/// Parses one simple effect phrase ("Deal 2 to an enemy unit.", "Draw 1.", "Stun a unit.",
/// "Give a friendly unit +2 Might this turn.", "Gain 1 XP.").
pub(super) fn parse_effect(phrase: &str) -> Option<Effect> {
	// "Draw 1. Then, if it's not your turn, discard 1.": the same as "… If …".
	let phrase = phrase.replace(". Then, if ", ". If ");
	let phrase = strip_reminder(&phrase).trim_end_matches('.').trim();
	// "Choose a unit. It gains [Shield 2] this combat." (rules: effect.this-combat)
	if let Some(keywords) = phrase
		.strip_prefix("Choose a unit. It gains ")
		.or_else(|| phrase.strip_prefix("choose a unit. It gains "))
		.and_then(|rest| rest.strip_suffix(" this combat"))
	{
		return Some(Effect::ThisCombat {
			effect: Box::new(parse_effect(&format!("Give a unit {keywords} this turn."))?),
		});
	}
	// "choose a unit you control here. Give it [Tank] this combat." (Durand Memorial): the same.
	if let Some(rest) = phrase
		.strip_prefix("Choose ")
		.or_else(|| phrase.strip_prefix("choose "))
		&& let Some((chosen, given)) = rest.split_once(". Give it ")
		&& let Some(keywords) = given.strip_suffix(" this combat")
	{
		return Some(Effect::ThisCombat {
			effect: Box::new(parse_effect(&format!(
				"Give {chosen} {keywords} this turn."
			))?),
		});
	}
	// "Deal 3 to all enemy units at a battlefield.": a battlefield chosen as it is played, the
	// group "here" there (rules: effect.at-battlefield).
	if let Some(head) = phrase.strip_suffix(" units at a battlefield")
		&& head.contains(" all ")
		&& let Some(inner @ Effect::Each { .. }) = parse_effect(&format!("{head} units here."))
	{
		return Some(Effect::AtBattlefield {
			with_your_units: false,
			apart: false,
			enemy: false,
			effect: Box::new(inner),
		});
	}
	// "Channel 1 rune exhausted. If you can't, draw 1.": the Rune Deck is empty.
	if let Some((channel, instead)) = phrase.split_once(". If you can't, ")
		&& let Some(channel @ Effect::Channel { count: 1, .. }) = parse_single(channel)
	{
		return Some(Effect::If {
			condition: Condition::at_most(Count::RunesInDeck, 0),
			effect: Box::new(parse_effect(instead)?),
			otherwise: Some(Box::new(channel)),
		});
	}
	// "Choose a friendly unit. The next time it would die this turn, heal it, exhaust it, and
	// recall it instead." (rules: replacement.die)
	if let Some(rest) = phrase.strip_prefix("Choose ")
		&& let Some((chosen, instead)) = rest
			.split_once(". The next time it would die this turn, ")
			.or_else(|| rest.split_once(". The next time it dies this turn, "))
	{
		return Some(Effect::InsteadOfDying {
			target: chosen_kind(&chosen.to_ascii_lowercase())?,
			effect: Box::new(parse_instead(instead)?),
		});
	}
	// "Do this 6 times: Deal 2 to a unit." Each time chooses its own target as it is played.
	let words = strip_reminder(phrase)
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ");
	if let Some((count, rest)) = words
		.strip_prefix("Do this ")
		.and_then(|rest| rest.split_once(" times: "))
		&& let Ok(count) = count.parse::<u32>()
		&& count >= 2
		&& let Some(effect) = parse_one(rest.trim_end_matches(['.', ' ']))
		&& effect.slots().len() == 1
	{
		return Some(Effect::Times {
			count: Amount::Fixed(count),
			effect: Box::new(effect),
		});
	}
	// "Give a friendly unit +1 Might this turn and [Stun] an enemy unit at its location.": the
	// second target is where the first one is (rules: target.same-battlefield).
	if let Some(rest) = phrase.strip_suffix(" at its location")
		&& let Some(effect @ Effect::Then { .. }) = parse_effect(rest)
		&& effect.slots().len() == 2
	{
		return Some(Effect::SameBattlefield {
			effect: Box::new(effect),
		});
	}
	if let Some(effect) = parse_dig(phrase) {
		return Some(effect);
	}
	if let Some(effect) = parse_pair(phrase) {
		return Some(effect);
	}
	if let Some(effect) = chosen_player(phrase) {
		return Some(effect);
	}
	if let Some(effect) = each_player(phrase) {
		return Some(effect);
	}
	// "Choose a friendly unit that's …. Give it +4 Might this turn.": "Give a friendly unit that's
	// … +4 Might this turn."
	if let Some(rest) = phrase.strip_prefix("Choose ")
		&& let Some((chosen, then)) = rest.split_once(". Give it ")
	{
		return parse_effect(&format!("Give {chosen} {then}"));
	}
	// "Choose an enemy gear. If it's [Empowered], disempower it. Otherwise, kill it.", "Choose a
	// unit at a battlefield. If it has 3 Might or less, banish it. Otherwise, return it to its
	// owner's hand.": one target, the instruction picked as it resolves.
	if let Some(rest) = phrase
		.strip_prefix("Choose ")
		.or_else(|| phrase.strip_prefix("choose "))
		&& let Some((chosen, rest)) = rest.split_once(". If ")
		&& let Some((condition, rest)) = rest.split_once(", ")
		&& let Some(condition) = parse_condition(condition)
		&& let Some((first, second)) = rest.split_once(". Otherwise, ")
	{
		let lower = chosen.to_ascii_lowercase();
		// "it" (the first one) is the chosen object.
		let chosen_it = |action: &str| {
			let mut done = false;
			action
				.split(' ')
				.map(|word| {
					if !done && word == "it" {
						done = true;
						lower.clone()
					} else {
						word.to_string()
					}
				})
				.collect::<Vec<_>>()
				.join(" ")
		};
		return Some(Effect::If {
			condition,
			effect: Box::new(parse_one(&chosen_it(first))?),
			otherwise: Some(Box::new(parse_one(&chosen_it(second))?)),
		});
	}
	// "Choose a battlefield. If there are 4 or more units there, you may return an enemy unit there
	// to its owner's hand.": the unit is at a battlefield with that many units.
	if let Some(rest) = phrase
		.strip_prefix("Choose a battlefield. If there are ")
		.or_else(|| phrase.strip_prefix("choose a battlefield. If there are "))
		&& let Some((count, then)) = rest.split_once(" or more units there, ")
		&& count.chars().all(|c| c.is_ascii_digit())
		&& then.matches(" there").count() == 1
	{
		return parse_effect(&then.replacen(
			" there",
			&format!(" at a battlefield with {count} or more units"),
			1,
		));
	}
	// "Choose a friendly unit. Move me to its location and it to my original location."
	if let Some(rest) = phrase
		.strip_prefix("Choose ")
		.or_else(|| phrase.strip_prefix("choose "))
		&& let Some(chosen) =
			rest.strip_suffix(". Move me to its location and it to my original location")
	{
		return Some(Effect::SwapPlaces {
			target: chosen_kind(&chosen.to_ascii_lowercase())?,
			other: None,
			either: None,
		});
	}
	// Alone, "it" and "its controller" refer to nothing chosen.
	if let Some(effect) = parse_one(phrase).filter(|effect| !refers_back(effect)) {
		return Some(effect);
	}
	// "Deal 1 to a unit. If I'm [Empowered], deal 2 to it instead.": one or the other.
	if let Some((first, second)) = phrase.split_once(". ")
		&& let (Some(condition), rest) = split_condition(second)
		&& let Some(instead) = rest.trim_end_matches('.').strip_suffix(" instead")
	{
		let otherwise = parse_effect(first)?;
		let effect = parse_one(instead)?;
		return Some(Effect::If {
			condition,
			effect: Box::new(effect),
			otherwise: Some(Box::new(otherwise)),
		});
	}
	// Sequences: "Deal 3 to a unit. Draw 1." / "Stun a unit, then draw 1." / "..., and draw 1".
	// A bare " and " joins two instructions only when nothing else reads the phrase ("Draw 2
	// and channel 1 rune exhausted"; not "a Bird token with [Deflect] and [Ganking]").
	const SEPARATORS: [&str; 4] = [", then ", " and then ", ", and ", " and "];
	parse_sequence(phrase, &SEPARATORS[..3], false)
		.or_else(|| parse_sequence(phrase, &SEPARATORS, false))
}

/// The effect of a trigger that gives "it" ("When an opponent plays a unit, [Stun] it. They
/// can't move it this turn."): its instructions may refer to it with nothing chosen before.
pub(super) fn given_it_effect(text: &str) -> Option<Effect> {
	let phrase = strip_reminder(text).trim_end_matches('.').trim();
	parse_one(phrase).or_else(|| parse_sequence(phrase, &[", then ", " and then ", ", and "], true))
}

/// What happens instead of a death (rules: replacement.die): "heal it, exhaust it, and recall it
/// instead", "banish it instead", "kill this instead. Recall that unit exhausted." ("this" is
/// the source, "it" and "that unit" the unit that would die).
pub(super) fn parse_instead(text: &str) -> Option<Effect> {
	let text = text
		.trim()
		.trim_end_matches('.')
		.replace(" instead", "")
		.replace("that unit", "it")
		.to_ascii_lowercase();
	let mut steps = Vec::new();
	for sentence in text.split(". ") {
		for part in sentence
			.split(", and ")
			.flat_map(|part| part.split(", "))
			.flat_map(|part| part.split(" and "))
		{
			match part.trim() {
				"kill this" | "kill me" => steps.push(Effect::Kill {
					target: TargetKind::ME,
				}),
				"heal it" => steps.push(Effect::Heal {
					target: TargetKind::IT,
				}),
				"exhaust it" => steps.push(Effect::Exhaust {
					target: TargetKind::IT,
				}),
				"recall it" => steps.push(Effect::recall(TargetKind::IT)),
				"recall it exhausted" => {
					steps.push(Effect::recall(TargetKind::IT));
					steps.push(Effect::Exhaust {
						target: TargetKind::IT,
					});
				}
				"banish it" => steps.push(Effect::Put {
					target: TargetKind::IT,
					to: PutTo::Banishment,
				}),
				_ => return None,
			}
		}
	}
	match steps.len() {
		0 => None,
		1 => steps.pop(),
		_ => Some(Effect::Then { steps }),
	}
}

/// "If I would die, kill Guardian Angel instead. Heal me, exhaust me, and recall me." (an
/// Equipment: "I" and "me" are the unit it is attached to, its own name is "this"), "If a
/// friendly unit would die, kill this instead. Heal that unit, exhaust it, and recall it."
/// (or "The next time a friendly unit would die, …"; rules: replacement.die).
pub(super) fn parse_replacement(line: &str, name: &str, equipment: bool) -> Option<Replacement> {
	let line = strip_reminder(line).trim();
	let (who, rest) = if equipment {
		(TargetKind::ME, line.strip_prefix("If I would die, ")?)
	} else {
		let rest = line
			.strip_prefix("The next time ")
			.or_else(|| line.strip_prefix("If "))?;
		let (who, rest) = rest.split_once(" would die, ")?;
		(chosen_kind(&who.to_ascii_lowercase())?, rest)
	};
	let mut text = rest.replace(name, "this");
	if equipment {
		text = text
			.split(' ')
			.map(|word| match word.trim_end_matches([',', '.']) {
				"me" => word.replacen("me", "it", 1),
				_ => word.to_string(),
			})
			.collect::<Vec<_>>()
			.join(" ");
	}
	Some(Replacement {
		who,
		attached: equipment,
		filter: TargetFilter::NONE,
		instead: parse_instead(&text)?,
		once_per_turn: false,
		kill_other: false,
		its_controller: false,
		weaker: false,
	})
}

/// The kind of "a friendly unit", "an enemy unit at a battlefield", "a friendly unit anywhere"
/// (lowercase): a target that is chosen (not "me", not "it").
pub(super) fn chosen_kind(text: &str) -> Option<TargetKind> {
	let text = text.trim();
	let text = text.strip_suffix(" anywhere").unwrap_or(text);
	match parse_single(&format!("kill {text}"))? {
		Effect::Kill { target } if !matches!(target, TargetKind::ME | TargetKind::IT) => {
			Some(target)
		}
		_ => None,
	}
}

/// Two chosen units ("a friendly unit and an enemy unit", "two units", "two friendly units
/// here"), lowercase. Units only: a pair never holds gear, spells or trash cards.
pub(super) fn chosen_pair(text: &str) -> Option<(TargetKind, TargetKind)> {
	let unit = |kind: TargetKind| (!kind.gear() && !kind.spell() && !kind.trash()).then_some(kind);
	if let Some(rest) = text.strip_prefix("two ") {
		let one = rest.replacen("units", "unit", 1);
		let one = chosen_kind(&format!("a {one}")).or_else(|| chosen_kind(&format!("an {one}")))?;
		return Some((unit(one)?, unit(one)?));
	}
	let (first, second) = text.split_once(" and ")?;
	Some((unit(chosen_kind(first)?)?, unit(chosen_kind(second)?)?))
}

/// The part of `original` at the same place as `part` in `lower`, its ASCII-lowercased copy
/// (same bytes, same offsets): the original case of a piece found in the lowercase text.
pub(super) fn same_span<'a>(lower: &str, part: &str, original: &'a str) -> &'a str {
	let start = part.as_ptr() as usize - lower.as_ptr() as usize;
	&original[start..start + part.len()]
}

/// Refers to the target of an earlier instruction ("it", "its controller").
pub(super) fn refers_back(effect: &Effect) -> bool {
	// "The next time you play a unit this turn, ready it": "it" is the unit played then.
	if matches!(
		effect,
		Effect::Later {
			at: Moment::YouPlay,
			..
		}
	) {
		return false;
	}
	effect.parts().iter().any(|part| {
		matches!(part, Effect::ItsController { .. }) || part.target_kind() == Some(TargetKind::IT)
	})
}

/// Instructions in order, split at sentence ends and at `separators`.
pub(super) fn parse_sequence(phrase: &str, separators: &[&str], given_it: bool) -> Option<Effect> {
	let mut steps = Vec::new();
	for sentence in phrase.split(". ") {
		let mut rest = sentence.trim().trim_end_matches('.');
		loop {
			let split = separators
				.iter()
				.filter_map(|separator| rest.find(separator).map(|at| (at, separator.len())))
				.min();
			match split {
				Some((at, len)) => {
					steps.push(parse_one(&rest[..at])?);
					rest = &rest[at + len..];
				}
				None => {
					steps.push(parse_one(rest)?);
					break;
				}
			}
		}
	}
	// A play chooses its targets one at a time, any number; abilities take one (see
	// `optional_effect`).
	let chosen = steps.iter().filter(|step| step.target().is_some()).count();
	// "It …", "Its controller …" refer to a target chosen before them.
	let referred = steps
		.iter()
		.position(refers_back)
		.is_none_or(|at| given_it || steps[..at].iter().any(|step| step.target().is_some()));
	let many = steps.len() > 1;
	// A play carries a destination per move, for the unit each moves: the moves must be steps
	// of their own ("Move a friendly unit, then move an enemy unit.").
	let destinations = chosen <= 1
		|| steps
			.iter()
			.all(|step| !step.chooses_destination() || matches!(step, Effect::Move { .. }));
	let effect = Effect::Then { steps };
	(many && referred && destinations).then_some(effect)
}

/// One instruction ("Deal 2 to an enemy unit") or a group instruction ("Deal 2 to all enemy
/// units here").
pub(super) fn parse_one(phrase: &str) -> Option<Effect> {
	let phrase = phrase.trim().trim_end_matches('.').trim();
	// "If it would die this turn, banish it instead." (rules: replacement.die)
	if let Some(rest) = phrase
		.strip_prefix("If it would die this turn, ")
		.or_else(|| phrase.strip_prefix("The next time it would die this turn, "))
		.or_else(|| phrase.strip_prefix("The next time it dies this turn, "))
	{
		return Some(Effect::InsteadOfDying {
			target: TargetKind::IT,
			effect: Box::new(parse_instead(rest)?),
		});
	}
	// "… at the end of this turn", "Disempower it at end of turn" (rules: effect.end-of-turn).
	// "Deal 3 to a unit at a battlefield. If this kills it, draw 1." (also "…, do this: draw 1."):
	// a reflexive ability after the damage (rules: trigger.if-kills).
	if let Some((deal, then)) = phrase
		.split_once(". If this kills it, do this: ")
		.or_else(|| phrase.split_once(". If this kills it, "))
		&& let Some(deal @ Effect::Deal { .. }) = parse_one(deal)
	{
		return Some(Effect::Then {
			steps: vec![
				deal,
				Effect::IfKillsIt {
					effect: Box::new(parse_one(then)?),
				},
			],
		});
	}
	if let Some(rest) = phrase
		.strip_suffix(" at the end of this turn")
		.or(phrase.strip_suffix(" at end of turn"))
	{
		return Some(Effect::AtEndOfTurn {
			effect: Box::new(parse_one(rest)?),
		});
	}
	// "at the start of your next Main Phase, you may move an enemy unit to this battlefield"
	// (rules: effect.later).
	if let Some(rest) = phrase
		.strip_prefix("at the start of your next Main Phase, ")
		.or_else(|| phrase.strip_prefix("At the start of your next Main Phase, "))
	{
		return Some(Effect::Later {
			at: Moment::MainPhase,
			play: None,
			times: 1,
			effect: Box::new(parse_one(rest)?),
		});
	}
	// "the next time you play a unit this turn, ready it and [Buff] it": "it" is the unit.
	if let Some(rest) = phrase
		.strip_prefix("the next time you play a unit this turn, ")
		.or_else(|| phrase.strip_prefix("The next time you play a unit this turn, "))
	{
		return Some(Effect::Later {
			at: Moment::YouPlay,
			play: Some(PlayFilter {
				card_type: Some(CardType::Unit),
				..PlayFilter::default()
			}),
			times: 1,
			effect: Box::new(given_it_effect(&rest.replace(" and ", ", and "))?),
		});
	}
	if let Some(effect) = parse_single(phrase) {
		return Some(effect);
	}
	// "Buff up to four friendly units.", "Move up to 2 friendly units to base.", "deal 1 to each
	// of up to 2 units": the instruction on each of up to N different targets (rule 355.13).
	if let Some(effect) = up_to_n(phrase) {
		return Some(effect);
	}
	// "If you played this from your hand, draw 1." (rule 135.2.b.5: checked as it resolves).
	if let (Some(condition), rest) = split_condition(phrase) {
		// "If I am at a battlefield, buff all other friendly units there.": "there" is "here".
		let here;
		let rest = if condition
			== Condition::from(Check::AtBattlefield {
				who: Subject::Me,
				controlled: false,
			})
			&& rest.trim_end_matches('.').ends_with(" there")
		{
			here = format!(
				"{} here",
				rest.trim_end_matches('.').trim_end_matches(" there")
			);
			here.as_str()
		} else {
			rest
		};
		return Some(Effect::If {
			condition,
			effect: Box::new(parse_effect(rest)?),
			otherwise: None,
		});
	}
	// "Draw 1 if your other units have total Might 5 or more."
	if let Some((head, tail)) = phrase.rsplit_once(" if ")
		&& let Some(condition) = parse_condition(tail)
	{
		return Some(Effect::If {
			condition,
			effect: Box::new(parse_one(head)?),
			otherwise: None,
		});
	}
	// "…, then an additional +1 Might this turn": more for the same unit.
	if let Some(rest) = phrase.strip_prefix("an additional ") {
		return parse_one(&format!("Give it {rest}"));
	}
	// "You may kill a gear": the target may be left out.
	if let Some(rest) = phrase
		.strip_prefix("You may ")
		.or_else(|| phrase.strip_prefix("you may "))
	{
		let effect = parse_one(rest)?;
		effect.target()?;
		if matches!(effect, Effect::May { .. }) {
			return Some(effect);
		}
		return Some(Effect::May {
			effect: Box::new(effect),
		});
	}
	// "Deal 2 to up to one enemy unit": the same as "you may" (rule 355.13).
	if phrase.contains("up to one ") {
		let one = phrase
			.replace("up to one other ", "another ")
			.replace("up to one enemy ", "an enemy ")
			.replace("up to one ", "a ");
		let effect = parse_one(&one)?;
		effect.target()?;
		return Some(Effect::May {
			effect: Box::new(effect),
		});
	}
	// "Its controller draws 2." / "Its controller plays a Gold gear token exhausted." / "Its
	// owner channels 1 rune exhausted."
	let owner = phrase.starts_with("Its owner ") || phrase.starts_with("its owner ");
	if let Some(rest) = phrase
		.strip_prefix("Its controller ")
		.or_else(|| phrase.strip_prefix("its controller "))
		.or_else(|| phrase.strip_prefix("Its owner "))
		.or_else(|| phrase.strip_prefix("its owner "))
	{
		let (verb, tail) = rest.split_once(' ')?;
		let verb = match verb {
			"draws" => "Draw",
			"plays" => "Play",
			"channels" => "Channel",
			_ => return None,
		};
		let effect = parse_one(&format!("{verb} {tail}"))?;
		if !matches!(
			effect,
			Effect::Draw { .. } | Effect::Token { .. } | Effect::Channel { .. }
		) {
			return None;
		}
		return Some(Effect::ItsController {
			effect: Box::new(effect),
			owner,
		});
	}
	// "The attacker and defender each [Add] {1}." (rules: trigger.combat-start-here)
	if let Some(rest) = phrase
		.strip_prefix("The attacker and defender each ")
		.or_else(|| phrase.strip_prefix("the attacker and defender each "))
	{
		let effect = parse_one(rest)?;
		if !matches!(effect, Effect::Add { .. } | Effect::Draw { .. }) {
			return None;
		}
		return Some(Effect::Combatants {
			effect: Box::new(effect),
		});
	}
	// A group: the same instruction on each unit of it.
	let lower = phrase
		.to_ascii_lowercase()
		.replace("[stun]", "stun")
		.replace("[buff]", "buff");
	let one = |verb: &str, group: &str, tail: &str| -> Option<Effect> {
		// "all damaged enemy units here", "all units with 2 Might or less": only those.
		let damaged = group.contains(" damaged ");
		let group = group.replacen(" damaged ", " ", 1);
		let (group, mut filter) = strip_filter(&group).unwrap_or((group, TargetFilter::default()));
		filter.damaged = damaged;
		let group = parse_group(&group)?;
		let member = match group.what {
			Chooses::Gear => "a gear",
			Chooses::UnitOrGear => "a unit or gear",
			_ => "a unit",
		};
		let mut effect = parse_single(&format!("{verb}{member}{tail}"))?;
		if filter != TargetFilter::default() {
			effect = Effect::Where {
				filter,
				effect: Box::new(effect),
			};
		}
		Some(Effect::Each {
			group,
			effect: Box::new(effect),
			weaker_than: None,
		})
	};
	for verb in ["kill ", "stun ", "ready ", "buff "] {
		if let Some(rest) = lower.strip_prefix(verb) {
			return one(verb, rest, "");
		}
	}
	// "Return all units with 2 Might or less to their owners' hands."
	if let Some(group) = lower
		.strip_prefix("return ")
		.and_then(|rest| rest.strip_suffix(" to their owners' hands"))
	{
		return one("return ", group, " to its owner's hand");
	}
	if let Some(group) = lower.strip_prefix("deal damage equal to my might to ") {
		return one("deal damage equal to my might to ", group, "");
	}
	if let Some(rest) = lower.strip_prefix("deal ") {
		let (amount, group) = rest.split_once(" to ")?;
		return one(&format!("deal {amount} to "), group, "");
	}
	if let Some(rest) = lower.strip_prefix("give ") {
		// "Give your other units here [Assault] this turn."
		if let Some((group, keywords)) = keywords_this_turn(rest) {
			return one("give ", group, &format!(" [{keywords} this turn"));
		}
		let (rest, floor) = match rest.strip_suffix(MINIMUM_ONE) {
			Some(rest) => (rest, MINIMUM_ONE),
			None => (rest, ""),
		};
		let rest = rest.strip_suffix(" might this turn")?;
		let (group, sign, amount) = match rest.rsplit_once(" +") {
			Some((group, amount)) => (group, '+', amount),
			None => {
				let (group, amount) = rest.rsplit_once(" -")?;
				(group, '-', amount)
			}
		};
		let group = group.trim_end_matches(" each");
		return one(
			"give ",
			group,
			&format!(" {sign}{amount} might this turn{floor}"),
		);
	}
	None
}

/// Splits "a spell that costs no more than {4} and no more than [rainbow]" (lowercase) into the
/// spell words and the cost filter.
pub(super) fn spell_filter(text: &str) -> Option<(&str, TargetFilter)> {
	let mut filter = TargetFilter::default();
	// "[rainbow][rainbow]" -> 2.
	let power = |text: &str| -> Option<u32> {
		let count = text.matches("[rainbow]").count() as u32;
		(count > 0 && text.replace("[rainbow]", "").is_empty()).then_some(count)
	};
	if let Some((who, cost)) = text.split_once(" that costs no more than ") {
		let (energy, more) = match cost.split_once(" and no more than ") {
			Some((energy, more)) => (energy, Some(more)),
			None => (cost, None),
		};
		filter.max_energy = Some(energy.strip_prefix('{')?.strip_suffix('}')?.parse().ok()?);
		if let Some(more) = more {
			filter.max_power = Some(power(more)?);
		}
		return Some((who, filter));
	}
	if let Some((who, cost)) = text.split_once(" with power cost ") {
		filter.min_power = Some(power(cost.strip_suffix(" or more")?)?);
		return Some((who, filter));
	}
	Some((text, filter))
}

/// "Buff up to four friendly units" as `up_to` of "Buff a friendly unit": the noun phrase after
/// "up to N" in the singular ("other friendly units" -> "another friendly unit"), with
/// "their"/"them" read as "its"/"it". Only for one target per time, and N of 2 or more ("up to
/// one" is a "you may").
pub(super) fn up_to_n(phrase: &str) -> Option<Effect> {
	let (head, rest) = phrase.split_once("up to ")?;
	let head = head.strip_suffix("each of ").unwrap_or(head);
	let (number, rest) = rest.split_once(' ')?;
	let count: u32 = match number {
		"two" | "2" => 2,
		"three" | "3" => 3,
		"four" | "4" => 4,
		"five" | "5" => 5,
		_ => return None,
	};
	// "Recycle up to 4 cards from trashes.": a card from a trash, each time.
	if let Some(tail) = rest.strip_prefix("cards from trashes") {
		let one = parse_one(&format!("{head}a card from a trash{tail}"))?;
		return (one.slots().len() == 1).then(|| Effect::UpTo {
			count,
			same_location: false,
			total_might: None,
			each_location: false,
			effect: Box::new(one),
		});
	}
	let rest = format!(" {rest}");
	let (noun, tail) = rest.split_once(" units")?;
	let noun = format!("{noun} unit").trim().to_string();
	let noun = match noun.strip_prefix("other ") {
		Some(other) => format!("another {other}"),
		None if noun.starts_with(['a', 'e', 'i', 'o', 'u']) => format!("an {noun}"),
		None => format!("a {noun}"),
	};
	let tail = tail
		.replace("their owners' hands", "its owner's hand")
		.replace("their base", "its base");
	let one = parse_one(&format!("{head}{noun}{tail}"))?;
	if one.slots().len() != 1 || refers_back(&one) {
		return None;
	}
	Some(Effect::UpTo {
		count,
		same_location: false,
		total_might: None,
		each_location: false,
		effect: Box::new(one),
	})
}

/// "…, to a minimum of 1 Might" (lowercase), after "-N Might this turn".
pub(super) const MINIMUM_ONE: &str = ", to a minimum of 1 might";
