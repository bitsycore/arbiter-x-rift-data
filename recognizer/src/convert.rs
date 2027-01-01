//! One card entry to a `CardDef`: its type, domains, keywords, then each line of text.

use super::*;

pub(super) fn card_type(name: &str) -> Option<CardType> {
	Some(match name {
		"Unit" => CardType::Unit,
		"Spell" => CardType::Spell,
		"Gear" => CardType::Gear,
		"Legend" => CardType::Legend,
		"Battlefield" => CardType::Battlefield,
		"Rune" => CardType::Rune,
		_ => return None,
	})
}

pub(super) fn domain(name: &str) -> Option<Domain> {
	Some(match name {
		"Fury" => Domain::Fury,
		"Calm" => Domain::Calm,
		"Mind" => Domain::Mind,
		"Body" => Domain::Body,
		"Chaos" => Domain::Chaos,
		"Order" => Domain::Order,
		_ => return None,
	})
}

/// Maps one card of the list. Returns `None` for cards the engine has no type for.
pub(super) fn convert(raw: &CardEntry) -> Option<CardDef> {
	let card_type = card_type(&raw.card_type)?;
	let domains: Vec<Domain> = raw.domains.iter().filter_map(|name| domain(name)).collect();
	let mut def = CardDef::simple(
		&format!("rb:{}", raw.id),
		raw.name.trim(),
		card_type,
		&domains,
	);
	def.energy_cost = raw.energy.unwrap_or(0);
	// The printed Power symbols are [C]: Power of any of the card's domains (rule 135.2.e.6).
	def.power_cost = raw.power.unwrap_or(0);
	if card_type == CardType::Unit {
		def.might = Some(raw.might.unwrap_or(0));
	}
	// "Unit Gear": a unit that is also gear (rule 178).
	def.also_gear = card_type == CardType::Unit && raw.also.iter().any(|kind| kind == "Gear");
	let supertype = raw.supertype.as_deref();
	def.champion = card_type == CardType::Unit && supertype == Some("Champion");
	def.signature = supertype == Some("Signature");
	// "You can't start the game with a token battlefield." (rule 185): not a card of a deck.
	def.token = card_type == CardType::Battlefield && supertype == Some("Token");
	def.tags = raw.tags.clone();
	let text = raw.text.as_deref().map(clean_text).unwrap_or_default();
	// The "•" lines of "choose one —" belong to the line that opens them.
	let mut lines: Vec<String> = Vec::new();
	for line in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
		match lines.last_mut() {
			Some(last) if line.starts_with('•') => {
				last.push(' ');
				last.push_str(line);
			}
			_ => lines.push(line.to_string()),
		}
	}
	let mut reading = Reading {
		raw,
		card_type,
		def,
		partial: false,
		only_at_battlefield: false,
	};
	for line in lines.iter().map(String::as_str) {
		if reading.by_hand(line) {
			continue;
		}
		// "Ganking (reminder)", "Hidden (reminder)": a keyword printed without its brackets.
		let bare;
		let line = match strip_reminder(line).trim() {
			word @ ("Ganking" | "Hidden") if line.contains('(') => {
				bare = format!("[{word}]{}", &line[word.len()..]);
				bare.as_str()
			}
			_ => line,
		};
		if reading.keyword_line(line) || reading.static_line(line) {
			continue;
		}
		// "Equip {1} (…)" without brackets (two Radiance gear in the catalogue): read as
		// "[Equip] {1}".
		let bracketed;
		let line = match line.strip_prefix("Equip ") {
			Some(rest) if card_type == CardType::Gear => {
				bracketed = format!("[Equip] {rest}");
				bracketed.as_str()
			}
			_ => line,
		};
		if reading.keyword_ability(line)
			|| reading.cost_or_aura(line)
			|| reading.ability(line)
			|| reading.spell_effect(line)
		{
			continue;
		}
		// Pure reminder text in parentheses does nothing.
		if line.starts_with('(') && line.ends_with(')') {
			continue;
		}
		note_unread(&raw.id, card_type, line);
		reading.partial = true;
	}
	let only_at_battlefield = reading.only_at_battlefield;
	reading.equipment();
	let Reading {
		mut def,
		mut partial,
		..
	} = reading;
	if only_at_battlefield {
		if def.activated.is_empty() {
			partial = true;
		}
		for ability in &mut def.activated {
			ability.condition = Some(
				Check::AtBattlefield {
					who: Subject::Me,
					controlled: false,
				}
				.into(),
			);
		}
	}
	def.partial = partial;
	def.text = raw.printed_text();
	Some(def)
}

/// A card being read, line by line: each reader takes a line and says whether it was its.
struct Reading<'a> {
	raw: &'a CardEntry,
	card_type: CardType,
	def: CardDef,
	/// A line no reader took: the card is only partly read.
	partial: bool,
	/// "Use my abilities only while I'm at a battlefield.": for all of them, once read.
	only_at_battlefield: bool,
}

impl Reading<'_> {
	/// A line read by hand (`manual.yaml`).
	fn by_hand(&mut self, line: &str) -> bool {
		let Reading { card_type, def, .. } = self;
		let card_type = *card_type;
		// Lines read by hand (`manual_line`).
		match manual_line(strip_reminder(line).trim()) {
			Some(Manual::Effect(effect))
				if card_type == CardType::Spell && def.effect.is_none() =>
			{
				def.effect = Some(effect);
				return true;
			}
			Some(Manual::Trigger(trigger)) if card_type != CardType::Spell => {
				def.triggers.push(*trigger);
				return true;
			}
			Some(Manual::Triggers(triggers)) if card_type != CardType::Spell => {
				def.triggers.extend(triggers);
				return true;
			}
			Some(Manual::AddsBattlefield(card)) => {
				def.adds_battlefield = Some(card);
				return true;
			}
			Some(Manual::Keyword(keyword)) => {
				def.keywords.push(keyword);
				return true;
			}
			Some(Manual::Prohibitions(prohibitions)) => {
				def.prohibitions.extend(prohibitions);
				return true;
			}
			Some(Manual::Covered) => return true,
			Some(Manual::Fields(yaml)) => {
				merge_fields(def, yaml);
				return true;
			}
			Some(Manual::Tag(tag)) => {
				def.tags.push(tag);
				return true;
			}
			Some(Manual::CostChanges(own, empowered)) => {
				def.cost_changes.extend(own);
				if !empowered.is_empty() {
					def.empowered
						.get_or_insert_with(Grant::default)
						.cost_changes
						.extend(empowered);
				}
				return true;
			}
			Some(Manual::NameTag) => {
				def.name_tag = true;
				return true;
			}
			Some(Manual::NameSpell) => {
				def.name_spell = true;
				return true;
			}
			Some(Manual::Aura(aura)) if card_type != CardType::Spell => {
				def.auras.push(aura);
				return true;
			}
			Some(Manual::TrashTrigger(trigger)) => {
				def.trash_triggers.push(*trigger);
				return true;
			}
			Some(Manual::TokenInstead(token)) => {
				def.token_instead = Some(token);
				return true;
			}
			Some(Manual::SpellExhaust(cost)) => {
				def.spell_exhaust = Some(cost);
				return true;
			}
			Some(Manual::Activated(ability)) if card_type != CardType::Spell => {
				def.activated.push(*ability);
				return true;
			}
			Some(Manual::Discount(discount)) => {
				def.discounts.push(discount);
				return true;
			}
			Some(Manual::FromTrash(cost, condition)) => {
				def.flow = Some(cost);
				def.flow_if = Some(condition);
				return true;
			}
			// Its own Equip chooses the unit copied with the unit equipped; attached by
			// another card's effect, its ability asks.
			Some(Manual::EquipCopy) => {
				for ability in &mut def.activated {
					if matches!(ability.effect, Effect::Equip { .. }) {
						ability.effect = Effect::Then {
							steps: vec![
								ability.effect.clone(),
								Effect::BecomeCopy {
									of: TargetKind::FRIENDLY_UNIT,
									attached: true,
								},
							],
						};
					}
				}
				def.triggers.push(Trigger {
					when: When::ATTACHED,
					effect: Effect::BecomeCopy {
						of: TargetKind::FRIENDLY_UNIT,
						attached: true,
					},
					optional: false,
					condition: None,
					once_per_turn: false,
				});
				return true;
			}
			Some(Manual::Replacement(replacement)) => {
				def.replacements.push(*replacement);
				return true;
			}
			Some(Manual::OptionalCost(action, discount)) => {
				def.cost_action = Some(*action);
				def.discounts.push(discount);
				return true;
			}
			_ => {}
		}
		false
	}

	/// Keyword lines: `[Tank] (reminder)` or `[Assault 2] [Ganking]`.
	fn keyword_line(&mut self, line: &str) -> bool {
		let Reading { card_type, def, .. } = self;
		let card_type = *card_type;
		// Keyword lines: `[Tank] (reminder)` or `[Assault 2] [Ganking]`.
		let mut rest = line;
		let mut keywords = Vec::new();
		while let Some((name, value, after)) = leading_keyword(rest) {
			if !printed_keywords().any(|keyword| keyword == name)
			|| matches!(name, "Legion" | "Deathknell" | "Level")
			// A unit with Deploy (played to any battlefield, even an enemy's): not yet.
			|| (name == "Deploy" && card_type != CardType::Gear)
			{
				break;
			}
			keywords.push(match value {
				Some(value) => format!("{}:{value}", name.to_ascii_lowercase()),
				None => name.to_ascii_lowercase(),
			});
			// "[Assault 2], [Shield 2]": a comma between them.
			rest = after.strip_prefix(',').unwrap_or(after).trim_start();
		}
		if !keywords.is_empty() && only_reminder(rest) {
			def.keywords.extend(keywords);
			return true;
		}
		false
	}

	/// A line that says what the card is or may do, with no trigger or cost of its own:
	/// replacements, alternative costs, flags, prohibitions, discounts.
	fn static_line(&mut self, line: &str) -> bool {
		let Reading {
			card_type,
			raw,
			def,
			only_at_battlefield,
			..
		} = self;
		let card_type = *card_type;
		// "The next time a friendly unit would die, kill this instead. …" (rules:
		// replacement.die)
		if matches!(card_type, CardType::Unit | CardType::Gear)
			&& let Some(replacement) = parse_replacement(line, raw.name.trim(), false)
		{
			def.replacements.push(replacement);
			return true;
		}
		// "If you've spent {4} or more to play a spell this turn, you may play me for [Mind]."
		// (rules: cost.alternative).
		if matches!(card_type, CardType::Unit | CardType::Gear | CardType::Spell)
			&& let Some((clause, cost)) = strip_reminder(line)
				.trim_end_matches('.')
				.strip_prefix("If ")
				.and_then(|rest| rest.split_once(", you may play me for "))
			&& let Some(condition) = parse_condition(clause)
			&& let Some(cost) = parse_cost(cost)
		{
			def.alternative = Some(cost);
			def.alternative_if = Some(condition);
			return true;
		}
		// "Use my abilities only while I'm at a battlefield." (for all of them, after the loop)
		if line == "Use my abilities only while I'm at a battlefield." {
			*only_at_battlefield = true;
			return true;
		}
		// "I can be played to a battlefield where there are enemy units (even if you don't have
		// units there)."
		if card_type == CardType::Unit
		&& line.eq_ignore_ascii_case(
			"I can be played to a battlefield where there are enemy units (even if you don't have units there).",
		) {
		def.keywords.push("play-to-enemies".into());
		return true;
	}
		// "Spells and abilities affecting units here each deal 1 Bonus Damage." (rules:
		// damage.bonus)
		if card_type == CardType::Battlefield
			&& strip_reminder(line).trim().eq_ignore_ascii_case(
				"Spells and abilities affecting units here each deal 1 Bonus Damage.",
			) {
			def.keywords.push("bonus-damage-here".into());
			return true;
		}
		if card_type == CardType::Unit
			&& strip_reminder(line)
				.trim()
				.eq_ignore_ascii_case("Your spells and abilities deal 1 Bonus Damage.")
		{
			def.keywords.push("bonus-damage".into());
			return true;
		}
		if card_type == CardType::Unit
			&& strip_reminder(line)
				.trim()
				.eq_ignore_ascii_case("Abilities of friendly gear deal 1 Bonus Damage.")
		{
			def.keywords.push(Keyword::GearBonusDamage.name().into());
			return true;
		}
		// "While a friendly unit defends alone, it gets +2 Might." (legends): checked for each
		// unit.
		if card_type == CardType::Legend
			&& let Some(might) = line
				.strip_prefix("While a friendly unit defends alone, it gets +")
				.and_then(|rest| rest.strip_suffix(" Might."))
				.and_then(|might| might.parse::<u32>().ok())
		{
			let it = Subject::It;
			def.auras.push(Aura {
				to: Query::units(Side::Friendly, TargetPlace::Board, false),
				grant: Grant {
					might,
					..Grant::default()
				},
				conditions: vec![
					Check::Defending { who: it }.into(),
					Check::Alone { who: it }.into(),
				],
				per: None,
			});
			return true;
		}
		if card_type == CardType::Unit
		&& strip_reminder(line).trim().eq_ignore_ascii_case(
			"While I'm at a battlefield, the Energy costs for spells you play is reduced by {1}, to a minimum of {1}.",
		) {
		def.cost_changes.push(
			CostChange::play(Side::Friendly, Some(Chooses::Spell), -1, 0)
				.at_least(1)
				.when(Check::AtBattlefield {
			who: Subject::Me,
			controlled: false,
		}.into()),
		);
		return true;
	}
		if card_type == CardType::Unit
			&& line.eq_ignore_ascii_case("You may play me to an open battlefield.")
		{
			def.keywords.push("play-to-open".into());
			return true;
		}
		// "I don't deal combat damage unless I'm at a battlefield with exactly one other unit you
		// control." (rules: pair).
		if card_type == CardType::Unit
			&& let Some(clause) = line
				.strip_prefix("I don't deal combat damage unless ")
				.and_then(|clause| clause.strip_suffix('.'))
			&& let Some(conditions) = while_conditions(&clause.to_ascii_lowercase())
			&& conditions.len() == 1
		{
			def.auras.push(Aura {
				to: Query::me(),
				grant: Grant {
					prohibitions: vec![Prohibition::me(Act::DealCombatDamage)],
					..Grant::default()
				},
				conditions: vec![!conditions[0].clone()],
				per: None,
			});
			return true;
		}
		// rules: cost.discount.
		if card_type == CardType::Unit
		&& line.eq_ignore_ascii_case(
			"While I'm in combat, friendly spells cost {1}[Rainbow] less to a minimum of {1}, and enemy spells cost {1}[Rainbow] more.",
		) {
		def.cost_changes.extend(CostChange::combat_spells());
		return true;
	}
		// "If an opponent controls a stunned unit, I cost {2} less and enter ready."
		if card_type == CardType::Unit
			&& let Some(rest) = line.strip_prefix("If ")
			&& let Some((clause, tail)) = rest.split_once(", I cost ")
			&& let Some(amount) = tail.strip_suffix(" less and enter ready.")
			&& let Some(cost) = parse_cost(amount)
			&& let Some(condition) = parse_condition(clause)
		{
			def.discounts.push(Discount {
				energy: cost.energy,
				power: cost.power,
				condition: Some(condition.clone()),
				..Discount::new(0)
			});
			def.auras.push(Aura {
				to: Query::me(),
				grant: Grant {
					keywords: vec!["enters-ready".into()],
					..Grant::default()
				},
				conditions: vec![condition],
				per: None,
			});
			return true;
		}
		// rules: move.tax.
		if card_type == CardType::Unit
		&& line.eq_ignore_ascii_case(
			"Opponents must pay [Rainbow] for each unit beyond the first to move multiple units to my battlefield at the same time.",
		) {
		def.cost_changes.push(CostChange::move_tax());
		return true;
	}
		if card_type == CardType::Unit
			&& line.eq_ignore_ascii_case("You may play me to an occupied enemy battlefield.")
		{
			def.keywords.push("play-to-occupied-enemy".into());
			return true;
		}
		// rules: cost.discount.
		if card_type == CardType::Battlefield
		&& line.eq_ignore_ascii_case(
			"While you control this battlefield, the first friendly non-token gear played each turn costs {1} less.",
		) {
		def.cost_changes
			.push(CostChange::first_played(Side::Friendly, Chooses::Gear, false));
		return true;
	}
		// "Ignore [Deflect] while paying this spell's cost."
		if card_type == CardType::Spell
			&& line.eq_ignore_ascii_case("ignore [deflect] while paying this spell's cost.")
		{
			def.cost_changes
				.push(CostChange::ignore_deflect(Side::Friendly, true));
			return true;
		}
		// "I have all [Exhaust] abilities of all friendly legends, units, and gear." (rules:
		// ability.borrowed).
		if card_type == CardType::Unit
			&& line.eq_ignore_ascii_case(
				"i have all exhaust abilities of all friendly legends, units, and gear.",
			) {
			def.keywords.push("borrow-exhaust".into());
			return true;
		}
		// "This enters exhausted." (gear), "I don't deal combat damage." (units).
		if card_type == CardType::Gear && line.eq_ignore_ascii_case("this enters exhausted.") {
			def.keywords.push("enters-exhausted".into());
			return true;
		}
		if card_type == CardType::Unit && line.eq_ignore_ascii_case("i don't deal combat damage.") {
			def.prohibitions
				.push(Prohibition::me(Act::DealCombatDamage));
			return true;
		}
		// "Increase the points needed to win the game by 1." (battlefields).
		if card_type == CardType::Battlefield
			&& line.eq_ignore_ascii_case("increase the points needed to win the game by 1.")
		{
			def.keywords.push("raise-victory-score".into());
			return true;
		}
		// "I must be assigned combat damage last." is [Backline] without its name.
		if card_type == CardType::Unit
			&& line.eq_ignore_ascii_case("i must be assigned combat damage last.")
		{
			def.keywords.push("backline".into());
			return true;
		}
		// "I can't move to base." (units), "Units can't move from here to base." (battlefields).
		if (card_type == CardType::Unit && line.eq_ignore_ascii_case("i can't move to base."))
			|| (card_type == CardType::Battlefield
				&& line.eq_ignore_ascii_case("units can't move from here to base."))
		{
			def.prohibitions
				.push(if card_type == CardType::Battlefield {
					Prohibition::here(Act::MoveToBase, Side::Any)
				} else {
					Prohibition::me(Act::MoveToBase)
				});
			return true;
		}
		// "While I'm at a battlefield, opponents can't score points." (rules: prohibition).
		if card_type == CardType::Unit
			&& line
				.eq_ignore_ascii_case("While I'm at a battlefield, opponents can't score points.")
		{
			def.prohibitions.push(
				Prohibition {
					whose: Some(Side::Enemy),
					..Prohibition::me(Act::Score)
				}
				.when(
					Check::AtBattlefield {
						who: Subject::Me,
						controlled: false,
					}
					.into(),
				),
			);
			return true;
		}
		// "I enter ready if …", "If …, I enter ready.": a self-aura, checked as I enter.
		if card_type == CardType::Unit
			&& let Some(aura) = parse_enter_ready(line)
		{
			def.auras.push(aura);
			return true;
		}
		// "I cost {1} less for each card in your trash.", "This costs {2} less if …".
		if matches!(card_type, CardType::Unit | CardType::Spell | CardType::Gear)
			&& let Some(discount) = parse_discount(line)
		{
			def.discounts.push(discount);
			return true;
		}
		// "This can't be countered." (spells).
		if card_type == CardType::Spell && line.eq_ignore_ascii_case("this can't be countered.") {
			def.prohibitions.push(Prohibition::me(Act::BeCountered));
			return true;
		}
		false
	}

	/// `[Equip] {1}[Fury]`, `[Empower] {3}` and the other keywords that are activated abilities.
	fn keyword_ability(&mut self, line: &str) -> bool {
		let Reading { card_type, def, .. } = self;
		let card_type = *card_type;
		// `[Equip] {1}[Fury] (reminder)` (gear) and `[Empower] {3} (reminder)`: activated abilities.
		if let Some((name, None, rest)) = leading_keyword(line) {
			let effect = match name {
				"Equip" if card_type == CardType::Gear => Some(Effect::Equip {
					target: TargetKind::FRIENDLY_UNIT,
				}),
				"Empower" if card_type != CardType::Spell => Some(Effect::Empower {
					target: TargetKind::ME,
				}),
				_ => None,
			};
			// "[Equip] {3}[Rainbow]. This ability's Energy cost is reduced by the Might of the
			// unit you choose."
			let rest = strip_reminder(rest);
			let (rest, reduce_by_might) = match rest.trim().strip_suffix(
				". This ability's Energy cost is reduced by the Might of the unit you choose.",
			) {
				Some(rest) => (rest, true),
				None => (rest, false),
			};
			// "[Empower] {12}. This ability costs {1} less for each rune you control." (rules:
			// cost.discount).
			if name == "Empower"
				&& card_type != CardType::Spell
				&& let Some(cost) = rest
					.trim()
					.strip_suffix(". This ability costs {1} less for each rune you control.")
					.and_then(parse_cost)
			{
				def.activated.push(Activated {
					energy: cost.energy,
					power: cost.power,
					reduce_per: Some(Count::Runes),
					..Activated::new(Effect::Empower {
						target: TargetKind::ME,
					})
				});
				return true;
			}
			// "[Empower] {5}. This ability costs {3} less if you control 4 or fewer runes.": one
			// ability for each case.
			if name == "Empower"
				&& card_type != CardType::Spell
				&& let Some((cost, less)) = rest.trim().split_once(". This ability costs {")
				&& let Some(less) = less.strip_suffix("} less if you control 4 or fewer runes.")
				&& let Ok(less) = less.parse::<u32>()
				&& let Some(cost) = parse_cost(cost)
			{
				for (energy, condition) in [
					(
						cost.energy.saturating_sub(less),
						Condition::at_most(Count::Runes, 4),
					),
					(cost.energy, Condition::at_least(Count::Runes, 5)),
				] {
					def.activated.push(Activated {
						energy,
						power: cost.power.clone(),
						condition: Some(condition),
						..Activated::new(Effect::Empower {
							target: TargetKind::ME,
						})
					});
				}
				return true;
			}
			// "[Empower] — Kill a friendly unit" (rules: cost.action).
			if name == "Empower"
				&& card_type != CardType::Spell
				&& rest
					.trim()
					.trim_start_matches(['—', '-', ' '])
					.eq_ignore_ascii_case("kill a friendly unit")
			{
				def.activated.push(Activated {
					kill_units: 1,
					..Activated::new(Effect::Empower {
						target: TargetKind::ME,
					})
				});
				return true;
			}
			// "[Empower] — Discard 1", "[Empower] — Discard a spell" (rules: cost.action).
			if name == "Empower"
				&& card_type != CardType::Spell
				&& let Some(what) = rest
					.trim()
					.trim_start_matches(['—', '-', ' '])
					.strip_prefix("Discard ")
			{
				let what = match what {
					"1" | "a card" => Some(None),
					"a spell" => Some(Some(Chooses::Spell)),
					"a unit" => Some(Some(Chooses::Unit)),
					_ => None,
				};
				if let Some(what) = what {
					def.activated.push(Activated {
						discard: 1,
						discard_what: what,
						..Activated::new(Effect::Empower {
							target: TargetKind::ME,
						})
					});
					return true;
				}
			}
			if name == "Equip" && card_type == CardType::Gear {
				let equip = || Effect::Equip {
					target: TargetKind::FRIENDLY_UNIT,
				};
				let cost_text = rest
					.trim()
					.trim_start_matches(['—', '-', ' '])
					.trim_end_matches('.');
				// "[Equip] — [Rainbow] or exhaust a friendly unit": two ways to pay, two
				// abilities (rules: cost.exhaust-unit).
				if let Some(cost) = cost_text
					.strip_suffix(" or exhaust a friendly unit")
					.and_then(parse_cost)
				{
					def.activated.push(Activated {
						energy: cost.energy,
						power: cost.power,
						..Activated::new(equip())
					});
					def.activated.push(Activated {
						exhaust_units: 1,
						..Activated::new(equip())
					});
					return true;
				}
				// "[Equip] — [Order], Kill a friendly unit" (rules: cost.action).
				if let Some(cost) = cost_text
					.strip_suffix(", Kill a friendly unit")
					.and_then(parse_cost)
				{
					def.activated.push(Activated {
						energy: cost.energy,
						power: cost.power,
						kill_units: 1,
						..Activated::new(equip())
					});
					return true;
				}
				// "[Equip] — Spend 1 XP" (rules: cost.xp).
				if let Some(xp) = cost_text
					.split(" (")
					.next()
					.and_then(|text| text.strip_prefix("Spend "))
					.and_then(|text| text.strip_suffix(" XP"))
					.and_then(|count| count.parse::<u32>().ok())
				{
					def.activated.push(Activated {
						xp,
						..Activated::new(equip())
					});
					return true;
				}
				// "[Equip] — [Chaos], Recycle 2 cards from your trash" (rules: cost.recycle).
				if let Some((head, recycled)) = cost_text.split_once(", Recycle ")
					&& let Some(count) = recycled
						.strip_suffix(" cards from your trash")
						.and_then(|count| count.parse::<u32>().ok())
					&& let Some(cost) = parse_cost(head)
				{
					def.activated.push(Activated {
						energy: cost.energy,
						power: cost.power,
						recycle: count,
						..Activated::new(equip())
					});
					return true;
				}
			}
			// "[Empower] — {1} or [Body]": either cost, one ability each (rules: keyword.empower).
			if let Some(effect) = &effect
				&& let Some((first, second)) = rest
					.trim()
					.trim_start_matches(['—', '-', ' '])
					.trim_end_matches('.')
					.split_once(" or ")
				&& let Some(first) = parse_cost(first)
				&& let Some(second) = parse_cost(second)
			{
				for cost in [first, second] {
					def.activated.push(Activated {
						energy: cost.energy,
						power: cost.power,
						..Activated::new(effect.clone())
					});
				}
				return true;
			}
			if let Some((effect, cost)) = effect.clone().zip(parse_cost(rest)) {
				def.activated.push(Activated {
					energy: cost.energy,
					power: cost.power,
					reduce_by_might,
					..Activated::new(effect)
				});
				return true;
			}
			// "[Empower] — Exhaust": only the source exhausts.
			if rest
				.trim()
				.trim_start_matches(['—', '-', ' '])
				.trim_end_matches('.')
				.trim()
				== "Exhaust"
				&& let Some(effect) = &effect
			{
				def.activated.push(Activated {
					exhaust: true,
					..Activated::new(effect.clone())
				});
				return true;
			}
			// "[Empower] — {1}, Exhaust": the source exhausts too.
			if let Some(cost) = rest
				.trim()
				.trim_start_matches(['—', '-', ' '])
				.trim_end_matches('.')
				.strip_suffix(", Exhaust")
				.and_then(parse_cost)
				&& let Some(effect) = effect
			{
				def.activated.push(Activated {
					energy: cost.energy,
					power: cost.power,
					exhaust: true,
					..Activated::new(effect)
				});
				return true;
			}
			// `[Empowered][>] I have +2 Might and [Ganking].` / `[Empowered][>] When I attack, …`
			if name == "Empowered" && card_type != CardType::Spell {
				let rest = rest.trim_start_matches("[>]").trim();
				// "Your spells cost {1}[Rainbow] less, to a minimum of {1}." (Applied Researchers)
				if rest == "Your spells cost {1}[Rainbow] less, to a minimum of {1}." {
					def.empowered
						.get_or_insert_with(Grant::default)
						.cost_changes
						.push(
							CostChange::play(Side::Friendly, Some(Chooses::Spell), -1, -1)
								.at_least(1),
						);
					return true;
				}
				// Ambessa, The Wolf: "I have +3 Might and can't be dealt damage unless I'm in combat."
				if let Some(head) =
					rest.strip_suffix(" and can't be dealt damage unless I'm in combat.")
					&& let Some(grant) = parse_grant_line(&format!("{head}."))
				{
					let empowered = def.empowered.get_or_insert_with(Grant::default);
					merge_grant(empowered, grant);
					empowered
						.prohibitions
						.push(Prohibition::me(Act::BeDealtDamage).unless_in_combat());
					return true;
				}
				// Mel, Newly Awakened
				if rest
					== "Your spells and abilities can't be countered. If a spell or ability you \
				control would give -Might to a unit it chooses, it gives an additional -1 Might."
				{
					let empowered = def.empowered.get_or_insert_with(Grant::default);
					empowered
						.keywords
						.push(Keyword::ChosenMinusMightMore.name().into());
					empowered.prohibitions.push(Prohibition {
						whose: Some(Side::Friendly),
						..Prohibition::me(Act::BeCountered)
					});
					return true;
				}
				// "Your units that are [Empowered] have +2 Might (including me).": an aura while
				// I am Empowered.
				if let Some(might) = strip_reminder(rest.trim().trim_end_matches('.'))
					.strip_prefix("Your units that are [Empowered] have +")
					.and_then(|rest| rest.trim_end_matches('.').trim().strip_suffix(" Might"))
					.and_then(|might| might.parse::<u32>().ok())
				{
					def.auras.push(Aura {
						to: Query::units(Side::Friendly, TargetPlace::Board, false).filtered(
							TargetFilter {
								empowered: true,
								..TargetFilter::NONE
							},
						),
						grant: Grant {
							might,
							..Grant::default()
						},
						conditions: vec![Check::Empowered { who: Subject::Me }.into()],
						per: None,
					});
					return true;
				}
				if let Some(grant) = parse_grant_line(rest) {
					merge_grant(def.empowered.get_or_insert_with(Grant::default), grant);
					return true;
				}
			}
		}
		false
	}

	/// Repeat and Flow costs, static abilities (auras), additional and optional costs.
	fn cost_or_aura(&mut self, line: &str) -> bool {
		let Reading { card_type, def, .. } = self;
		let card_type = *card_type;
		// "[Repeat] — Discard 1 (reminder)": repeating costs a card of the hand (rules:
		// keyword.repeat, cost.action).
		if card_type == CardType::Spell
			&& let Some(("Repeat", None, rest)) = leading_keyword(line)
			&& strip_reminder(rest)
				.trim_start_matches(['—', '-', ' '])
				.trim()
				.eq_ignore_ascii_case("discard 1")
		{
			def.repeat = vec![Cost::default()];
			def.repeat_action = Some(CostAction {
				any_number: false,
				action: Effect::DiscardCard {
					target: TargetKind::CARD_IN_HAND,
				},
				optional: false,
			});
			return true;
		}
		// "[Repeat] — {1} / [Rainbow] / {1}[Rainbow] (reminder)": several Repeat costs, each
		// paid on its own (rules: keyword.repeat).
		if card_type == CardType::Spell
			&& let Some(("Repeat", None, rest)) = leading_keyword(line)
			&& let Some(costs) = strip_reminder(rest)
				.trim()
				.strip_prefix('—')
				.filter(|costs| costs.contains('/'))
				.and_then(|costs| {
					costs
						.split('/')
						.map(|cost| parse_cost(cost.trim()))
						.collect::<Option<Vec<_>>>()
				}) {
			def.repeat = costs;
			return true;
		}
		// Spells: `[Repeat] {2}`, `[Flow] {3}[Rainbow]` (optional and alternative costs).
		if card_type == CardType::Spell
			&& let Some((name, cost)) = cost_keyword(line)
		{
			match name {
				"Repeat" => def.repeat = vec![cost],
				_ => def.flow = Some(cost),
			}
			return true;
		}
		// "I enter ready." (units).
		if card_type == CardType::Unit
			&& strip_reminder(line).eq_ignore_ascii_case("i enter ready.")
		{
			def.keywords.push("enters-ready".into());
			return true;
		}
		// "I can't be chosen by enemy spells and abilities[ unless I'm in combat]." (units).
		if card_type == CardType::Unit {
			let prohibition = match strip_reminder(line).to_ascii_lowercase().as_str() {
				"i can't be chosen by enemy spells and abilities." => {
					Some(Prohibition::me(Act::BeChosen))
				}
				"i can't be chosen by enemy spells and abilities unless i'm in combat." => {
					Some(Prohibition::me(Act::BeChosen).unless_in_combat())
				}
				_ => None,
			};
			if let Some(prohibition) = prohibition {
				def.prohibitions.push(prohibition);
				return true;
			}
		}
		// "Your units have +1 Might. If I'm [Empowered], they have +2 Might instead.": the aura,
		// and the difference while Empowered.
		if let Some((first, second)) = line.split_once(". If I'm [Empowered], they have +")
			&& let Some(more) = second
				.strip_suffix(" Might instead.")
				.and_then(|might| might.parse::<u32>().ok())
			&& let Some(aura) = parse_aura(&format!("{first}."))
			&& aura.grant.might > 0
			&& more > aura.grant.might
			&& !aura.to.is_me()
		{
			let mut empowered = aura.clone();
			empowered.grant.might = more - aura.grant.might;
			empowered
				.conditions
				.push(Check::Empowered { who: Subject::Me }.into());
			def.auras.push(aura);
			def.auras.push(empowered);
			return true;
		}
		// Static abilities: "Your Mechs have [Shield]", "[Level 6][>] I have +2 Might".
		let deploy = def.keywords.iter().any(|keyword| keyword == "deploy");
		if let Some(aura) = parse_aura(line).filter(|aura| match card_type {
			CardType::Unit => true,
			// "I" is a unit; legends and gear have no "here" (but gear with Deploy stays at a
			// battlefield).
			CardType::Gear | CardType::Legend => {
				!aura.to.is_me()
					&& (aura.to.place != TargetPlace::Here || deploy)
					&& aura
						.conditions
						.iter()
						.all(|condition| condition.subject().is_none())
			}
			// A battlefield: "Units here have +1 Might" (every player's units there).
			CardType::Battlefield => {
				!aura.to.is_me()
					&& aura.to.place == TargetPlace::Here
					&& aura.to.whose == Side::Any
					&& aura.conditions.is_empty()
			}
			_ => false,
		}) {
			def.auras.push(aura);
			return true;
		}
		// "[Show Off] a card with [Hidden]. (As you play me, …)" (rules: keyword.show-off).
		if let Some(rest) = line.strip_prefix("[Show Off] ")
			&& def.show_off.is_none()
			&& let Some(show) = show_off(rest)
		{
			def.show_off = Some(show);
			return true;
		}
		// "As an additional cost to play this, kill a friendly unit." (rules: cost.action)
		if matches!(card_type, CardType::Unit | CardType::Gear | CardType::Spell)
			&& def.cost_action.is_none()
			&& let Some((cost, discount, effect)) = parse_cost_action(line)
			&& (effect.is_none() || card_type == CardType::Spell)
		{
			def.cost_action = Some(cost);
			def.discounts.extend(discount);
			// A spell's "If you do, …": the start of its instructions.
			if let Some(effect) = effect {
				def.effect = Some(match def.effect.take() {
					None => effect,
					Some(Effect::Then { mut steps }) => {
						steps.insert(0, effect);
						Effect::Then { steps }
					}
					Some(other) => Effect::Then {
						steps: vec![effect, other],
					},
				});
			}
			return true;
		}
		// "You may spend 3 XP as an additional cost to play me." (rules: cost.xp), "… If you do,
		// I cost {3} less." (rules: cost.discount).
		let (xp_line, xp_less) = match line.split_once(" If you do, I cost {") {
			Some((head, less)) => (
				head,
				less.strip_suffix("} less.")
					.and_then(|less| less.parse::<u32>().ok()),
			),
			None => (line, None),
		};
		if let Some(xp) = xp_line
			.strip_prefix("You may spend ")
			.and_then(|rest| {
				rest.strip_suffix(" XP as an additional cost to play me.")
					.or_else(|| rest.strip_suffix(" XP as an additional cost to play this."))
			})
			.and_then(|xp| xp.parse::<u32>().ok())
			&& def.additional.is_none()
			&& (xp_less.is_some() || xp_line == line)
		{
			def.additional = Some(Cost::default());
			def.additional_xp = xp;
			if let Some(less) = xp_less {
				def.discounts.push(Discount {
					condition: Some(Check::PaidAdditional.into()),
					..Discount::new(less)
				});
			}
			return true;
		}
		// An optional additional cost; "If you do, …" happens as it is played (a play trigger
		// for permanents, the start of the instructions for spells).
		if matches!(card_type, CardType::Unit | CardType::Gear | CardType::Spell)
			&& def.additional.is_none()
			&& let Some((cost, effect)) = parse_additional(line)
		{
			def.additional = Some(cost);
			if let Some(effect) = effect {
				if card_type == CardType::Spell {
					let paid = Effect::If {
						condition: Check::PaidAdditional.into(),
						effect: Box::new(effect),
						otherwise: None,
					};
					def.effect = Some(match def.effect.take() {
						None => paid,
						Some(Effect::Then { mut steps }) => {
							steps.push(paid);
							Effect::Then { steps }
						}
						Some(other) => Effect::Then {
							steps: vec![other, paid],
						},
					});
				} else {
					def.triggers.push(Trigger {
						when: When::PLAYED,
						effect,
						optional: false,
						condition: Some(Check::PaidAdditional.into()),
						once_per_turn: false,
					});
				}
			}
			return true;
		}
		// "[Deathknell][>] Repeat this gear's play effect.": the play trigger read above, again
		// when this dies.
		if let Some(rest) = line.strip_prefix("[Deathknell][>] ")
			&& rest.starts_with("Repeat this gear's play effect.")
			&& let Some(played) = def
				.triggers
				.iter()
				.find(|trigger| trigger.when == When::PLAYED && trigger.condition.is_none())
				.cloned()
		{
			def.triggers.push(Trigger {
				when: When::DIES,
				..played
			});
			return true;
		}
		false
	}

	/// Triggered, then activated abilities.
	fn ability(&mut self, line: &str) -> bool {
		let Reading { card_type, def, .. } = self;
		let card_type = *card_type;
		let deploy = def.keywords.iter().any(|keyword| keyword == "deploy");
		let hidden = def.keywords.iter().any(|keyword| keyword == "hidden");
		// Permanent abilities (triggered, then activated), then spell effects. Battlefields only
		// have "here" triggers; "me" makes no sense on a battlefield or legend.
		let permanent = matches!(card_type, CardType::Unit | CardType::Gear);
		// Checked on the opening as triggers read it ("Once each turn, when you conquer, …").
		let opening = once_per_turn(line)
			.unwrap_or_else(|| line.to_string())
			.to_ascii_lowercase();
		let legend_only = LEGEND_ONLY.iter().any(|prefix| opening.starts_with(prefix));
		if (permanent || matches!(card_type, CardType::Battlefield | CardType::Legend))
		&& let Some(triggers) = parse_trigger(line).filter(|triggers| {
			match card_type {
				CardType::Unit => !legend_only,
				// A legend watches the cards you play and your conquests and holds; its "me"
				// is the legend ("ready me", "exhaust me"), nothing "here".
				CardType::Legend => triggers.iter().all(|trigger| {
					matches!(
						trigger.when,
						When {
							on: On::YouPlay(_),
							..
						}
							| When::CONQUER
							| When::HOLD
							| When::WIN_COMBAT
							| When::START_OF_TURN
							| When::END_OF_TURN
							| When::FRIENDLY_UNIT_DIES
							| When::OTHER_FRIENDLY_UNIT_DIES
							| When::FRIENDLY_UNITS_DIE
							| When::ENEMY_UNITS_DIE
							| When::FRIENDLY_UNIT_BECOMES_MIGHTY
							| When::YOU_BANISH
							| When {
								on: On::YouStun,
								..
							}
							| When::YOU_EMPOWER_OTHER
							| When::YOU_HIDE
					) && trigger.effect.parts().iter().all(|part| {
						part.kinds()
							.iter()
							.all(|kind| !kind.here() && !kind.other())
							&& !matches!(part, Effect::Each { group, .. } if group.place == TargetPlace::Here || group.other)
					}) && (legend_only
						|| matches!(
							trigger.when,
							When {
							on: On::YouPlay(_),
							..
						}
								| When::START_OF_TURN
								| When::END_OF_TURN
								| When::FRIENDLY_UNIT_DIES
								| When::OTHER_FRIENDLY_UNIT_DIES
								| When::FRIENDLY_UNITS_DIE
								| When::ENEMY_UNITS_DIE
								| When::FRIENDLY_UNIT_BECOMES_MIGHTY
								| When::YOU_BANISH
								| When {
									on: On::YouStun,
									..
								}
								| When::YOU_EMPOWER_OTHER
								| When::YOU_HIDE
						))
				}),
				// Gear stays in a base: it never holds, conquers, fights or moves. Gear with
				// Deploy is at a battlefield: "When you hold here", "When you conquer here".
				CardType::Gear => {
					!legend_only
						&& triggers.iter().all(|trigger| {
							matches!(
								trigger.when,
								When::PLAYED
									| When::DIES | When::DISCARDED
									| When::START_OF_TURN
									| When::END_OF_TURN
									| When::EXHAUSTED
									| When {
							on: On::YouPlay(_),
							..
						}
									| When::FRIENDLY_UNIT_DIES
									| When::OTHER_FRIENDLY_UNIT_DIES
									| When::FRIENDLY_UNITS_DIE
									| When::ENEMY_UNITS_DIE
							) || (deploy
								&& matches!(
									trigger.when,
									When::HOLD | When::CONQUER | When::WIN_COMBAT
								))
								// Hidden gear is played from its battlefield's facedown zone.
								|| (hidden && trigger.when == When::PLAYED_FROM_FACEDOWN)
								// "When you move an enemy unit" (rules: trigger.by-you).
								|| matches!(
									trigger.when.on,
									On::YouMove
										| On::YouStun | On::YouSpendBuff
										| On::YouDiscard | On::YouRecycle
										| On::OpponentScores
								)
								|| trigger.when == When::watch(On::Readied, TargetKind::FRIENDLY_UNIT)
								// Watching units from the base ("When a friendly unit attacks
								// alone"), not "here"; a Deploy gear at its battlefield watches
								// "here" ("When one or more friendly units attack here").
								|| (!trigger.when.is_mine()
									&& (!trigger.when.who.here() || deploy) && matches!(
									trigger.when.on,
									On::Attack
										| On::Defend | On::Dies | On::Move
										| On::MoveToBattlefield | On::Buffed
								))
						})
				}
				_ => {
					!legend_only
						&& triggers.iter().all(|trigger| {
							(matches!(
								trigger.when,
								When::HOLD
									| When::CONQUER | When::HIDE_HERE
									| When::COMBAT_START | When::DEFEND
							) || matches!(
								trigger.when.on,
								On::PlayedHere
									| On::ReturnedHere | On::MoveFromHere
									| On::PlayerPlays(_)
							))
								&& (!trigger.effect.needs_source_beyond_here()
									// "another unit they control here": not the unit
									// played (see `trigger_targets`).
									|| (trigger.when.on == On::PlayedHere
										&& !trigger.effect.kinds().contains(&TargetKind::ME)))
						})
				}
			}
		}) {
		def.triggers.extend(triggers);
		return true;
	}
		if permanent && let Some(abilities) = parse_activated_modes(line) {
			def.activated.extend(abilities);
			return true;
		}
		// A battlefield's ability only when every player may use it (rules: ability.any-player).
		if matches!(
			card_type,
			CardType::Unit | CardType::Gear | CardType::Legend | CardType::Battlefield
		) && let Some(ability) = parse_activated(line).filter(|ability| match card_type {
			CardType::Legend => !ability.effect.needs_source(),
			CardType::Battlefield => ability.any_player,
			_ => true,
		}) {
			def.activated.push(ability);
			return true;
		}
		false
	}

	/// A spell's instructions (and its Level line).
	fn spell_effect(&mut self, line: &str) -> bool {
		let Reading { card_type, def, .. } = self;
		let card_type = *card_type;
		// A spell's "[Level 6][>] Give it +3 Might this turn instead.", "[Level 6][>] [Stun] an
		// enemy unit.": with 6 XP or more, that instead or too (rules: keyword.level).
		if card_type == CardType::Spell
			&& let Some(previous) = def.effect.clone()
			&& let Some(("Level", Some(xp), rest)) = leading_keyword(line)
		{
			let text = strip_reminder(rest.strip_prefix("[>]").unwrap_or(rest))
				.trim()
				.trim_end_matches('.');
			let condition: Condition = Check::Level { xp }.into();
			let effect = match text.strip_suffix(" instead") {
				Some(text) => given_it_effect(text).map(|effect| Effect::If {
					condition,
					effect: Box::new(effect),
					otherwise: Some(Box::new(previous.clone())),
				}),
				// Its target is chosen only with that much XP (`TargetSlot::level`).
				None => parse_effect(text).map(|effect| {
					let leveled = Effect::If {
						condition,
						effect: Box::new(effect),
						otherwise: None,
					};
					match previous.clone() {
						Effect::Then { mut steps } => {
							steps.push(leveled);
							Effect::Then { steps }
						}
						other => Effect::Then {
							steps: vec![other, leveled],
						},
					}
				}),
			};
			if let Some(effect) = effect.filter(|effect| !effect.needs_source()) {
				def.effect = Some(effect);
				return true;
			}
		}
		if card_type == CardType::Spell {
			let mut rest = line;
			let mut speed = Vec::new();
			while let Some((name, None, after)) = leading_keyword(rest) {
				if !matches!(name, "Action" | "Reaction") {
					break;
				}
				speed.push(name.to_ascii_lowercase());
				rest = after;
			}
			// "Choose one — • Deal 4 to a unit at a battlefield. • Kill a gear." (each mode may
			// choose its own target; rules: play.mode).
			// "Choose one you haven't already chosen —": each repeat takes a new mode.
			let fresh = rest
				.trim()
				.starts_with("Choose one you haven't already chosen —");
			if def.effect.is_none()
				&& let Some(modes) = rest.trim().strip_prefix("Choose one —").or_else(|| {
					rest.trim()
						.strip_prefix("Choose one you haven't already chosen —")
				}) {
				let one = modes
					.split('•')
					.map(str::trim)
					.filter(|mode| !mode.is_empty())
					.map(|mode| parse_effect(mode).filter(|effect| !effect.needs_source()))
					.collect::<Option<Vec<_>>>();
				if let Some(one) = one.filter(|one| one.len() >= 2) {
					def.keywords.extend(speed);
					def.effect = Some(Effect::Choose {
						one,
						count: 1,
						fresh,
					});
					return true;
				}
			}
			// A spell has no "me".
			// "Here" needs a battlefield the spell doesn't have.
			if let Some(effect) = parse_effect(rest).filter(|effect| !effect.needs_source()) {
				// A later line continues the spell's instructions (one target at most).
				let combined = match &def.effect {
					None => Some(effect),
					Some(previous) => {
						let mut steps = match previous.clone() {
							Effect::Then { steps } => steps,
							other => vec![other],
						};
						match effect {
							Effect::Then { steps: more } => steps.extend(more),
							other => steps.push(other),
						}
						let chosen = steps.iter().filter(|step| step.target().is_some()).count();
						(chosen <= 1).then_some(Effect::Then { steps })
					}
				};
				if let Some(effect) = combined {
					def.keywords.extend(speed);
					def.effect = Some(effect);
					return true;
				}
			}
		}
		false
	}

	/// Equipment: Might bonus and effect text go to the unit it is attached to.
	fn equipment(&mut self) {
		let Reading {
			raw, def, partial, ..
		} = self;
		if let Some((bonus, effect)) = raw.equipment() {
			let mut grant = Grant {
				might: bonus,
				..Grant::default()
			};
			for line in effect
				.lines()
				.map(str::trim)
				.filter(|line| !line.is_empty())
			{
				// Reminder text only ("(I am a copy of the chosen unit.)").
				if line.starts_with('(') && line.ends_with(')') {
					continue;
				}
				if let Some(replacement) = parse_replacement(line, raw.name.trim(), true) {
					def.replacements.push(replacement);
					continue;
				}
				// Skyfall of Areion: "My hold effects are also conquer effects, and vice versa."
				// (rules: trigger.hold-conquer): "my" is the unit it is attached to.
				if line == "My hold effects are also conquer effects, and vice versa." {
					grant.keywords.push(Keyword::HoldConquer.name().into());
					continue;
				}
				match manual_line(strip_reminder(line).trim()) {
					Some(Manual::Aura(aura)) => {
						def.auras.push(aura);
						continue;
					}
					// A trigger the unit gets while it is attached ("I" is the unit).
					Some(Manual::Trigger(trigger)) => {
						grant.triggers.push(*trigger);
						continue;
					}
					// "I" is the unit it is attached to.
					Some(Manual::Prohibitions(prohibitions)) => {
						grant.prohibitions.extend(prohibitions);
						continue;
					}
					Some(Manual::Keyword(keyword)) => {
						grant.keywords.push(keyword);
						continue;
					}
					Some(Manual::Tag(tag)) => {
						grant.tags.push(tag);
						continue;
					}
					_ => {}
				}
				// "[Level 3][>] I have an additional +1 Might.": a conditional bonus, kept as an
				// aura on the gear that the engine gives the unit it is attached to.
				// "I have +2 Might while I'm at a battlefield with exactly one other unit you control.":
				// "I" is the unit it is attached to ("it" for the engine).
				if let Some(aura) = parse_aura(line)
					.map(|mut aura| {
						for condition in &mut aura.conditions {
							if *condition == (Check::Paired { who: Subject::Me }).into() {
								*condition = Check::Paired { who: Subject::It }.into();
							}
						}
						aura
					})
					.filter(|aura| {
						aura.to.is_me()
							&& !aura.conditions.is_empty()
							&& aura.per.is_none()
							&& aura.grant.keywords.is_empty()
							&& aura.conditions.iter().all(|condition| {
								condition.subject().is_none()
									|| *condition == (Check::Paired { who: Subject::It }).into()
							})
					}) {
					def.auras.push(aura);
					continue;
				}
				match parse_grant_line(line) {
					Some(part) => merge_grant(&mut grant, part),
					None => {
						note_unread(&raw.id, format_args!("Equipment"), line);
						*partial = true;
					}
				}
			}
			def.equipment = Some(grant);
		}
	}
}
