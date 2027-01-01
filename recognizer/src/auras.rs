//! Auras: static grants, "enters ready", counted Might, scopes.

use super::*;

/// "I enter ready if you control no other units." / "If an opponent controls a battlefield, I
/// enter ready.": I have `enters-ready` while the condition holds (it matters as I enter).
pub(super) fn parse_enter_ready(line: &str) -> Option<Aura> {
	let text = line.trim().trim_end_matches('.');
	let condition = match text.strip_prefix("I enter ready if ") {
		Some(rest) => rest,
		None => text.strip_prefix("If ")?.strip_suffix(", I enter ready")?,
	};
	let condition = parse_condition(condition)?;
	Some(Aura {
		to: Query::me(),
		grant: Grant {
			tags: Vec::new(),
			minimum: 0,
			less: 0,
			activated: Vec::new(),
			might: 0,
			keywords: vec!["enters-ready".into()],
			triggers: Vec::new(),
			cost_changes: Vec::new(),
			prohibitions: Vec::new(),
		},
		conditions: vec![condition],
		per: None,
	})
}

/// "I have +1 Might for each friendly gear.", "My Might is increased by your points.", "My Might
/// is increased by the number of cards in your trash.": a self-aura counted per thing.
pub(super) fn parse_counted_aura(line: &str) -> Option<Aura> {
	let lower = strip_reminder(line)
		.trim()
		.trim_end_matches('.')
		.to_ascii_lowercase();
	// "I have [Assault] equal to the number of enemy units here.": one instance per counted thing.
	if let Some((keyword, counted)) = lower
		.strip_prefix("i have [")
		.and_then(|rest| rest.split_once("] equal to the number of "))
		&& matches!(keyword, "assault" | "shield")
	{
		let per = match counted {
			"gear you control" => Count::Gear,
			counted => Count::Objects(counted_objects(counted)?),
		};
		return Some(Aura {
			to: Query::me(),
			grant: Grant {
				keywords: vec![keyword.into()],
				..Grant::default()
			},
			conditions: Vec::new(),
			per: Some(per),
		});
	}
	let (might, per) = if let Some(rest) = lower.strip_prefix("i have +") {
		let (might, counted) = rest.split_once(" might for each ")?;
		(might.parse().ok()?, parse_count(counted)?)
	} else {
		let rest = lower.strip_prefix("my might is increased by ")?;
		let per = match rest {
			"your points" => Count::Points,
			"the number of cards in your trash" => Count::CardsInTrash,
			_ => return None,
		};
		(1, per)
	};
	// An aura can't count Might (it would read itself).
	if per.reads_might() {
		return None;
	}
	Some(Aura {
		to: Query::me(),
		grant: Grant {
			tags: Vec::new(),
			minimum: 0,
			less: 0,
			activated: Vec::new(),
			might,
			keywords: Vec::new(),
			triggers: Vec::new(),
			cost_changes: Vec::new(),
			prohibitions: Vec::new(),
		},
		conditions: Vec::new(),
		per: Some(per),
	})
}

/// A static ability line: "Your Mechs have [Shield].", "Other friendly units here have
/// [Assault].", "Other friendly units have +1 Might here.", "Your tokens enter ready.",
/// "[Level 6][>] I have +2 Might and [Ganking].".
pub(super) fn parse_aura(line: &str) -> Option<Aura> {
	let mut aura = parse_aura_line(line)?;
	// "… at my battlefield": not in a base, where a bare "here" holds (rules: target.here-base).
	if line.contains(" at my battlefield") {
		aura.conditions.push(
			Check::AtBattlefield {
				who: Subject::Me,
				controlled: false,
			}
			.into(),
		);
	}
	Some(aura)
}

fn parse_aura_line(line: &str) -> Option<Aura> {
	if let Some(aura) = parse_counted_aura(line) {
		return Some(aura);
	}
	let mut line = strip_reminder(line).trim();
	// "Your gear with [Deploy] have [Action]." (rules: aura.hand): the cards in your hand.
	if let Some((keyword, given)) = line
		.strip_prefix("Your gear with [")
		.and_then(|rest| rest.split_once("] have ["))
		&& let Some(given) = given.strip_suffix("].")
		&& let Some(keyword) = Keyword::parse(&keyword.to_ascii_lowercase())
		&& Keyword::parse(&given.to_ascii_lowercase()).is_some()
	{
		return Some(Aura {
			to: Query::from(TargetKind::new(
				Chooses::Gear,
				Side::Friendly,
				TargetPlace::Hand,
				false,
			))
			.filtered(TargetFilter {
				keyword: Some(keyword),
				..TargetFilter::NONE
			}),
			grant: Grant {
				keywords: vec![given.to_ascii_lowercase()],
				..Grant::default()
			},
			conditions: Vec::new(),
			per: None,
		});
	}
	let mut level = None;
	if let Some(("Level", Some(value), rest)) = leading_keyword(line) {
		level = Some(value);
		line = rest.strip_prefix("[>]").unwrap_or(rest).trim();
	}
	let line = line.trim_end_matches('.').trim();
	// "… have [Deflect] if they didn't already": a keyword is had once.
	let line = line.strip_suffix(" if they didn't already").unwrap_or(line);
	// "While I'm buffed, I have …": conditions on the source.
	let mut conditions = Vec::new();
	// "If you've discarded a card this turn, I have [Assault] and [Ganking].", "If you've spent
	// {4} or more to play a spell this turn, I have +4 Might.": the same as "While".
	let line = match line
		.strip_prefix("If ")
		.and_then(|rest| rest.split_once(", "))
		.filter(|(_, rest)| rest.starts_with("I have "))
		.and_then(|(clause, rest)| Some((parse_condition(clause)?, rest)))
	{
		Some((condition, rest)) => {
			conditions.push(condition);
			rest
		}
		None => line,
	};
	// "I have +2 Might while I'm attacking with another unit.": the same as "While …, I have …".
	let fronted;
	let line = match line.trim_end_matches('.').split_once(" while ") {
		Some((grant, clause)) if line.starts_with("I have ") => {
			fronted = format!("While {clause}, {grant}.");
			fronted.as_str()
		}
		_ => line,
	};
	let line = match line.strip_prefix("While ") {
		Some(rest) => {
			let (clause, rest) = rest.split_once(", ")?;
			conditions = while_conditions(&clause.to_ascii_lowercase())?;
			rest
		}
		None => line,
	};
	// "[Level 16][>] I can't be chosen by enemy spells and abilities." (without a level it is
	// the plain `untargetable` keyword).
	if line == "I can't be chosen by enemy spells and abilities"
		&& let Some(xp) = level
	{
		conditions.insert(0, Check::Level { xp }.into());
		return Some(Aura {
			to: parse_scope("I")?,
			grant: Grant {
				prohibitions: vec![Prohibition::me(Act::BeChosen)],
				..Grant::default()
			},
			conditions,
			per: None,
		});
	}
	// "I have an additional +1 Might": the same as "+1 Might".
	let owned = line.replace(" have an additional ", " have ");
	let line = owned.as_str();
	let (subject, grant, here) = match line
		.strip_suffix(" enter ready")
		.or_else(|| line.strip_suffix(" enters ready"))
		// "I have +1 Might and enter ready" is a grant with more.
		.filter(|subject| !subject.contains(" have "))
	{
		Some(subject) => (
			subject,
			Grant {
				keywords: vec!["enters-ready".into()],
				..Grant::default()
			},
			false,
		),
		None => {
			let (subject, rest) = [" each have ", " have ", " has "]
				.iter()
				.find_map(|separator| line.split_once(separator))?;
			let (rest, here) = match rest.strip_suffix(" here") {
				Some(rest) => (rest, true),
				None => (rest, false),
			};
			// "I have +1 Might and enter ready."
			let (rest, ready) = match rest.strip_suffix(" and enter ready") {
				Some(rest) => (rest, true),
				None => (rest, false),
			};
			// "Units here have "Exhaust: Gain 1 XP."" (rules: ability.granted).
			let mut grant = match rest
				.strip_prefix('"')
				.and_then(|rest| rest.strip_suffix('"'))
			{
				Some(ability) => Grant {
					activated: vec![parse_activated(ability)?],
					..Grant::default()
				},
				None => parse_grant_line(rest)?,
			};
			if ready {
				grant.keywords.push("enters-ready".into());
			}
			(subject, grant, here)
		}
	};
	if !grant.triggers.is_empty() {
		return None;
	}
	let mut to = parse_scope(subject)?;
	if here {
		to.place = TargetPlace::Here;
	}
	// "I enter ready" without a level is the plain `enters-ready` keyword.
	if to.is_me() && level.is_none() && grant.keywords == ["enters-ready"] {
		return None;
	}
	if let Some(xp) = level {
		conditions.insert(0, Check::Level { xp }.into());
	}
	Some(Aura {
		to,
		grant,
		conditions,
		per: None,
	})
}

/// The units an aura line speaks of: "I", "Units here", "Friendly units", "Your other units",
/// "Your token units", "Your Mechs".
pub(super) fn parse_scope(subject: &str) -> Option<Query> {
	let mut scope = Query::default();
	let mut text = subject.trim();
	if text == "I" {
		return Some(Query::me());
	}
	// "Units here with [Tank]": a printed keyword.
	if let Some((before, with)) = text.split_once(" with [") {
		let keyword = with.strip_suffix(']')?;
		if keyword.contains(['[', ']']) {
			return None;
		}
		scope.filter.keyword = Some(Keyword::parse(&keyword.to_ascii_lowercase())?);
		text = before;
	}
	if let Some(rest) = text
		.strip_suffix(" here")
		.or_else(|| text.strip_suffix(" at my battlefield"))
	{
		text = rest;
		scope.place = TargetPlace::Here;
	}
	let mut lower = text.to_ascii_lowercase();
	// "Other buffed friendly units": only units with a buff.
	if let Some(at) = lower.find("buffed ")
		&& (at == 0 || lower[..at].ends_with(' '))
	{
		scope.filter.buffed = true;
		lower.replace_range(at..at + "buffed ".len(), "");
	}
	match lower.as_str() {
		"units" => scope.whose = Side::Any,
		"other units" => {
			scope.whose = Side::Any;
			scope.other = true;
		}
		"champion units" => {
			scope.whose = Side::Any;
			scope.filter.champion = true;
		}
		"friendly units" | "your units" | "units you control" => {}
		"other friendly units" | "your other units" | "other units you control" => {
			scope.other = true
		}
		"enemy units" => scope.whose = Side::Enemy,
		"your gear" | "friendly gear" => scope.what = Chooses::Gear,
		"your token units" | "friendly token units" => scope.filter.token = true,
		// "Your tokens enter ready.": gear tokens too.
		"your tokens" => {
			scope.what = Chooses::UnitOrGear;
			scope.filter.token = true;
		}
		// "Bird, Cat, Dog, Poro, and Ivern units": any of these tags.
		_ if !text.starts_with("Your ") && lower.ends_with(" units") => {
			let names = text.strip_suffix(" units")?.replace(", and ", ", ");
			let names = names.replace(" and ", ", ");
			for name in names.split(", ") {
				let name = name.trim();
				if !name.chars().next()?.is_uppercase() || name.contains(['[', ']', ' ']) {
					return None;
				}
				scope.tags.push(name.to_string());
			}
			scope.whose = Side::Any;
		}
		_ => {
			// "Your Mechs", "Your Sand Soldiers": a tag (capitalized, plural).
			let name = text.strip_prefix("Your ")?.strip_suffix('s')?;
			if !name.chars().next()?.is_uppercase() || name.contains(['[', ']']) {
				return None;
			}
			scope.tags = vec![name.to_string()];
		}
	}
	Some(scope)
}

/// What a card gains (Empowered text, Equipment effect text): `I have +2 Might and [Ganking].`,
/// a keyword line `[Assault 2]`, or a trigger `When I attack, …`.
pub(super) fn parse_grant_line(line: &str) -> Option<Grant> {
	let mut grant = Grant::default();
	if let Some(triggers) = parse_trigger(line) {
		grant.triggers = triggers;
		return Some(grant);
	}
	let body = strip_reminder(line).trim_end_matches('.').trim();
	let body = body.strip_prefix("I have ").unwrap_or(body);
	for part in body.split(", ").flat_map(|part| part.split(" and ")) {
		let part = part.trim().trim_start_matches("and ").trim();
		if let Some(might) = part
			.strip_prefix('+')
			.and_then(|rest| rest.strip_suffix(" Might"))
		{
			grant.might += might.parse::<u32>().ok()?;
			continue;
		}
		let (name, value, rest) = leading_keyword(part)?;
		if !rest.is_empty()
			|| !printed_keywords().any(|keyword| keyword == name)
			|| matches!(name, "Legion" | "Deathknell" | "Level")
		{
			return None;
		}
		grant.keywords.push(match value {
			Some(value) => format!("{}:{value}", name.to_ascii_lowercase()),
			None => name.to_ascii_lowercase(),
		});
	}
	(grant.might > 0 || !grant.keywords.is_empty()).then_some(grant)
}

pub(super) fn merge_grant(into: &mut Grant, grant: Grant) {
	into.might += grant.might;
	into.keywords.extend(grant.keywords);
	into.triggers.extend(grant.triggers);
}
