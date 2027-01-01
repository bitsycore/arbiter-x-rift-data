//! Activated abilities.

use super::*;

/// Parses an activated ability: `Exhaust: Draw 1.`, `{2}, Exhaust: Deal 1 to a unit.`,
/// `Exhaust: [Reaction] — Draw 1.`, `{1}[Mind], Exhaust: ...`. Costs other than Energy, Power and
/// Exhaust are not supported.
pub(super) fn parse_activated(line: &str) -> Option<Activated> {
	let mut ability = Activated::new(Effect::KillSelf);
	// "[Reaction][>] Exhaust: …": the speed written before the cost.
	let mut line = line.trim();
	while let Some((name @ ("Reaction" | "Action"), None, rest)) = leading_keyword(line) {
		match name {
			"Reaction" => ability.reaction = true,
			_ => ability.action = true,
		}
		line = rest.trim_start_matches("[>]").trim_start();
	}
	// "[Level 6][>] [>>][Reaction][>] Exhaust: …": usable only at that level.
	let mut level = None;
	if let Some(("Level", Some(xp), rest)) = leading_keyword(line) {
		level = Some(Condition::from(Check::Level { xp }));
		line = rest
			.trim_start_matches("[>]")
			.trim_start()
			.trim_start_matches("[>>]")
			.trim_start();
		while let Some((name @ ("Reaction" | "Action"), None, rest)) = leading_keyword(line) {
			match name {
				"Reaction" => ability.reaction = true,
				_ => ability.action = true,
			}
			line = rest.trim_start_matches("[>]").trim_start();
		}
	}
	let (cost, effect) = line.split_once(": ")?;
	// "… Use only if you've chosen an enemy unit this turn and only once each turn."
	let effect = match effect.split_once(" Use only if ") {
		Some((effect, rest)) => {
			let rest = rest.trim_end_matches('.');
			let clause = match rest.strip_suffix(" and only once each turn") {
				Some(clause) => {
					ability.once_per_turn = true;
					clause
				}
				None => rest,
			};
			level = Some(parse_condition(clause)?);
			effect
		}
		None => effect,
	};
	// "… Use this ability only while I'm at a battlefield."
	let effect = match effect.split_once(" Use this ability only while I'm at a battlefield.") {
		Some((effect, rest)) => {
			ability.condition = Some(
				Check::AtBattlefield {
					who: Subject::Me,
					controlled: false,
				}
				.into(),
			);
			format!("{effect}{rest}")
		}
		None => effect.to_string(),
	};
	// "… Each player may use this ability once on their turn (even if they don't control this
	// battlefield)." (rules: ability.any-player)
	let effect = match effect.split_once(" Each player may use this ability once on their turn") {
		Some((effect, _)) => {
			ability.any_player = true;
			ability.once_per_turn = true;
			effect.to_string()
		}
		None => effect,
	};
	for part in cost.split(", ") {
		let part = part.trim();
		if part == "Exhaust" {
			ability.exhaust = true;
			continue;
		}
		if part == "Kill this" || part == "Kill me" {
			ability.kill_self = true;
			continue;
		}
		// "Discard 1" (rules: cost.action).
		if let Some(count) = part
			.strip_prefix("Discard ")
			.and_then(|count| count.parse::<u32>().ok())
		{
			ability.discard += count;
			continue;
		}
		// "Discard a gear" (rules: cost.action).
		if let Some(what) = match part {
			"Discard a gear" => Some(Chooses::Gear),
			"Discard a unit" => Some(Chooses::Unit),
			"Discard a spell" => Some(Chooses::Spell),
			_ => None,
		} {
			ability.discard += 1;
			ability.discard_what = Some(what);
			continue;
		}
		// "Kill a friendly unit", "Kill a friendly gear", "Kill a friendly unit or gear" (rules:
		// cost.action).
		if let Some(what) = match part {
			"Kill a friendly unit" => Some(None),
			"Kill a friendly gear" => Some(Some(Chooses::Gear)),
			"Kill a friendly unit or gear" => Some(Some(Chooses::UnitOrGear)),
			_ => None,
		} {
			ability.kill_units += 1;
			ability.kill_what = what;
			continue;
		}
		// rules: keyword.empower.
		if part == "Disempower me" || part == "Disempower this" {
			ability.disempower = true;
			continue;
		}
		// rules: buff.spend.
		if part == "Spend my buff" {
			ability.spend_buff = true;
			continue;
		}
		// "Recycle 1 from your trash" (rules: cost.recycle).
		if let Some(count) = part
			.strip_prefix("Recycle ")
			.and_then(|rest| rest.strip_suffix(" from your trash"))
			.and_then(|count| count.parse::<u32>().ok())
		{
			ability.recycle += count;
			continue;
		}
		// "Recycle a unit from your trash".
		if let Some(kind) = part
			.strip_prefix("Recycle a ")
			.and_then(|rest| rest.strip_suffix(" from your trash"))
		{
			let (what, None) = dig_kind(kind)? else {
				return None;
			};
			ability.recycle += 1;
			ability.recycle_what = what;
			continue;
		}
		// "Spend 3 XP".
		if let Some(amount) = part
			.strip_prefix("Spend ")
			.and_then(|rest| rest.strip_suffix(" XP"))
		{
			ability.xp += amount.parse::<u32>().ok()?;
			continue;
		}
		let cost = parse_cost(part)?;
		ability.energy += cost.energy;
		ability.power.extend(cost.power);
	}
	let mut effect = effect.trim();
	// The reminder text after the condition.
	if let Some(at) = effect.find(". (") {
		effect = &effect[..at + 1];
	}
	// "[Legion] —": the effect only if another card was played this turn; the cost is paid
	// either way.
	let mut legion = false;
	while let Some((name, None, rest)) = leading_keyword(effect) {
		match name {
			"Reaction" => ability.reaction = true,
			"Action" => ability.action = true,
			"Legion" => legion = true,
			// "[Add] {1}", "[Stun] an enemy unit", "[Buff] a unit": the effect itself.
			_ => break,
		}
		effect = rest.trim_start_matches(['—', '-', ',', ' ']);
	}
	// Abilities choose one target at most.
	// Its player and targets are asked one at a time; a move carries one destination, for its
	// first target.
	ability.effect = parse_effect(effect)
		.filter(|effect| effect.slots().len() <= 1 || !effect.chooses_destination())?;
	if legion {
		ability.effect = Effect::If {
			condition: Check::Legion.into(),
			effect: Box::new(ability.effect),
			otherwise: None,
		};
	}
	if let Some(level) = level {
		ability.condition = Some(match ability.condition.take() {
			Some(condition) => condition.and(level),
			None => level,
		});
	}
	Some(ability)
}

/// "Spend my buff: Choose one you've not chosen this turn — • Deal 2 to a unit at a battlefield.
/// • Ready me.": one ability per mode, each with the same cost and usable once a turn (choosing
/// only a mode not chosen this turn is using each at most once).
pub(super) fn parse_activated_modes(line: &str) -> Option<Vec<Activated>> {
	let (cost, modes) = line.split_once(": Choose one you've not chosen this turn —")?;
	modes
		.split('•')
		.map(str::trim)
		.filter(|mode| !mode.is_empty())
		.map(|mode| {
			let mut ability = parse_activated(&format!("{cost}: {mode}"))?;
			ability.once_per_turn = true;
			Some(ability)
		})
		.collect::<Option<Vec<_>>>()
		.filter(|abilities| abilities.len() >= 2)
}
