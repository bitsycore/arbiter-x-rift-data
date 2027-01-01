//! Targets, groups, tags and filters.

use super::*;

/// "all enemy units here", "friendly units", "your units", "other friendly units", "all units at
/// battlefields", "each enemy unit": a group of units affected without being chosen.
pub(super) fn parse_group(text: &str) -> Option<Query> {
	let (text, place) = if let Some(rest) = text
		.strip_suffix(" here")
		.or_else(|| text.strip_suffix(" at my battlefield"))
	{
		(rest, TargetPlace::Here)
	} else if let Some(rest) = text.strip_suffix(" at battlefields") {
		(rest, TargetPlace::Battlefield)
	} else if let Some(rest) = text.strip_suffix(" in combat") {
		(rest, TargetPlace::Combat)
	} else {
		(text, TargetPlace::Board)
	};
	let all = text.starts_with("all ") || text.starts_with("each ");
	let text = text
		.trim_start_matches("all ")
		.trim_start_matches("each ")
		.trim_start_matches("of ");
	// "your mechs": the friendly units with that printed tag.
	if let Some(tag) = text.strip_prefix("your ").and_then(plural_tag) {
		let mut query = Query::units(Side::Friendly, place, false);
		query.tags = vec![tag];
		return Some(query);
	}
	let (side, other) = match text {
		"friendly units" | "your units" | "units you control" | "friendly unit" => {
			(Side::Friendly, false)
		}
		"other friendly units"
		| "your other units"
		| "other units you control"
		| "other friendly unit" => (Side::Friendly, true),
		"enemy units" | "enemy unit" => (Side::Enemy, false),
		"units" | "unit" if all => (Side::Any, false),
		"other units" if all => (Side::Any, true),
		// "Return all units and gear to their owners' hands."
		"units and gear" if all => {
			return Some(Query::from(TargetKind::new(
				Chooses::UnitOrGear,
				Side::Any,
				place,
				false,
			)));
		}
		// "Kill all gear."
		"gear" if all => {
			return Some(Query::from(TargetKind::new(
				Chooses::Gear,
				Side::Any,
				place,
				false,
			)));
		}
		_ => return None,
	};
	Some(Query::units(side, place, other))
}

/// A tag named in the plural, lowercase ("mechs" -> "Mech"); not a card type or a word of the
/// rules.
pub(super) fn plural_tag(word: &str) -> Option<String> {
	const NOT_TAGS: [&str; 11] = [
		"units",
		"runes",
		"cards",
		"spells",
		"champions",
		"tokens",
		"legends",
		"battlefields",
		"opponents",
		"players",
		"others",
	];
	if NOT_TAGS.contains(&word) || !word.chars().all(|letter| letter.is_ascii_lowercase()) {
		return None;
	}
	capitalized(word.strip_suffix('s')?)
}

/// A one-word tag as printed ("mech" -> "Mech").
pub(super) fn capitalized(word: &str) -> Option<String> {
	let mut letters = word.chars();
	let first = letters.next()?;
	if !word.chars().all(|letter| letter.is_ascii_alphabetic()) {
		return None;
	}
	Some(first.to_ascii_uppercase().to_string() + letters.as_str())
}

/// A filter on a printed tag.
pub(super) fn tag_filter(tag: &str) -> Option<TargetFilter> {
	Some(TargetFilter {
		tag: Some(Tag::new(tag)?),
		..TargetFilter::NONE
	})
}

/// Takes a filter on the chosen unit out of an instruction (lowercase): "with 3 might or less",
/// "calm ([calm])". `None` if it has none.
pub(super) fn strip_filter(lower: &str) -> Option<(String, TargetFilter)> {
	// "one of your other units here": another friendly unit here.
	let mut plain = lower.replace("one of your other units", "another friendly unit");
	let mut filter = TargetFilter::default();
	// "a unit that's [Empowered]" (rules: keyword.empower).
	if plain.contains(" that's [empowered]") {
		plain = plain.replace(" that's [empowered]", "");
		filter.empowered = true;
	}
	if let Some(at) = plain.find(" with ") {
		let tail = &plain[at + " with ".len()..];
		let digits = tail.chars().take_while(char::is_ascii_digit).count();
		if digits > 0 && tail[digits..].starts_with(" might or less") {
			filter.max_might = tail[..digits].parse().ok();
			let end = at + " with ".len() + digits + " might or less".len();
			plain.replace_range(at..end, "");
		}
	}
	for (name, domain) in [
		("fury", Domain::Fury),
		("calm", Domain::Calm),
		("mind", Domain::Mind),
		("body", Domain::Body),
		("chaos", Domain::Chaos),
		("order", Domain::Order),
	] {
		// "a friendly unit that's in combat with an enemy Fury unit or that's being chosen by an
		// enemy Fury spell".
		let threatened = format!(
			" that's in combat with an enemy {name} ([{name}]) unit or that's being chosen by an enemy {name} spell"
		);
		if plain.contains(&threatened) {
			plain = plain.replace(&threatened, "");
			filter.threatened_by = Some(domain);
			break;
		}
		let words = format!(" {name} ([{name}]) unit");
		if plain.contains(&words) {
			plain = plain.replace(&words, " unit");
			filter.domain = Some(domain);
			break;
		}
	}
	// "an enemy unit here with less might than me" (rules: filter.less-might).
	if plain.contains(" with less might than me") {
		plain = plain.replacen(" with less might than me", "", 1);
		filter.less_might_than_me = true;
	}
	// "a non-dragon unit": not that printed tag.
	if let Some(at) = plain.find(" non-")
		&& let Some(word) = plain[at + " non-".len()..].split(' ').next()
		&& word != "token"
		&& let Some(tag) = capitalized(word).and_then(|tag| Tag::new(&tag))
		&& plain[at + " non-".len() + word.len()..].starts_with(" unit")
	{
		let end = at + " non-".len() + word.len();
		plain.replace_range(at..end, "");
		filter.not_tag = Some(tag);
	}
	// "a bird, cat, dog, or poro": a unit with one of those tags.
	if plain.contains(" a bird, cat, dog, or poro") {
		plain = plain.replacen(" a bird, cat, dog, or poro", " a unit", 1);
		filter.pet = true;
	}
	// "a gear with energy cost {4} or less", "… no more than {1}", "… no more than my might"
	// (rules: target.cost).
	if let Some(at) = plain.find(" with energy cost ") {
		let tail = &plain[at + " with energy cost ".len()..];
		let (energy, words) = if let Some(rest) = tail.strip_prefix("no more than ") {
			(rest, "no more than ".len())
		} else {
			(tail, 0)
		};
		if energy.starts_with("my might") {
			filter.max_energy_my_might = true;
			let end = at + " with energy cost ".len() + words + "my might".len();
			plain.replace_range(at..end, "");
		} else if let Some(close) = energy.find('}')
			&& energy.starts_with('{')
			&& let Ok(value) = energy[1..close].parse::<u32>()
		{
			let after = &energy[close + 1..];
			let suffix = if words == 0 && after.starts_with(" or less") {
				" or less".len()
			} else if words > 0 {
				0
			} else {
				usize::MAX
			};
			if suffix != usize::MAX {
				filter.max_energy = Some(value);
				let end = at + " with energy cost ".len() + words + close + 1 + suffix;
				plain.replace_range(at..end, "");
			}
		}
	}
	// "an attacking enemy unit", "an enemy unit attacking here".
	if plain.contains(" an attacking ") {
		plain = plain.replacen(" an attacking ", " an ", 1);
		filter.attacking = true;
	} else if plain.contains(" attacking here") {
		plain = plain.replacen(" attacking here", " here", 1);
		filter.attacking = true;
	}
	// "an enemy unit at a battlefield with 4 or more units" (from "choose a battlefield. If there
	// are 4 or more units there, … an enemy unit there").
	if let Some(at) = plain.find(" at a battlefield with ") {
		let start = at + " at a battlefield".len();
		let tail = &plain[start + " with ".len()..];
		let digits = tail.chars().take_while(char::is_ascii_digit).count();
		if digits > 0 && tail[digits..].starts_with(" or more units") {
			filter.min_units_there = tail[..digits].parse().ok();
			let end = start + " with ".len() + digits + " or more units".len();
			plain.replace_range(start..end, "");
		}
	}
	(filter != TargetFilter::default()).then_some((plain, filter))
}

/// A target on the board, read word by word (lowercase): "me" / "this", "it", or an article
/// ("a", "an", "another"), then "enemy" / "friendly", then "unit", "gear" or "unit or gear", then
/// "you control" and "at a battlefield" / "here". "another" leaves out the source.
pub(super) fn parse_target(text: &str) -> Option<TargetKind> {
	match text {
		// "this": a gear's word for itself.
		"me" | "this" => return Some(TargetKind::ME),
		"it" => return Some(TargetKind::IT),
		_ => {}
	}
	let (other, rest) = if let Some(rest) = text.strip_prefix("another ") {
		(true, rest)
	} else {
		(
			false,
			text.strip_prefix("a ")
				.or_else(|| text.strip_prefix("an "))?,
		)
	};
	let (place, rest) = if let Some(rest) = rest.strip_suffix(" at a battlefield") {
		(TargetPlace::Battlefield, rest)
	} else if let Some(rest) = rest.strip_suffix(" at a different location") {
		(TargetPlace::Elsewhere, rest)
	} else if let Some(rest) = rest.strip_suffix(" here") {
		(TargetPlace::Here, rest)
	} else if let Some(rest) = rest
		.strip_suffix(" in a base")
		.or_else(|| rest.strip_suffix(" at a base"))
	{
		(TargetPlace::Base, rest)
	} else {
		(TargetPlace::Board, rest)
	};
	let (mut whose, rest) = if let Some(rest) = rest.strip_prefix("enemy ") {
		(Side::Enemy, rest)
	} else if let Some(rest) = rest.strip_prefix("friendly ") {
		(Side::Friendly, rest)
	} else {
		(Side::Any, rest)
	};
	let rest = match rest.strip_suffix(" you control") {
		Some(rest) if whose == Side::Any => {
			whose = Side::Friendly;
			rest
		}
		Some(_) => return None,
		None => rest,
	};
	let what = match rest {
		"unit" => Chooses::Unit,
		"gear" => Chooses::Gear,
		"unit or gear" => Chooses::UnitOrGear,
		_ => return None,
	};
	Some(TargetKind::new(what, whose, place, other))
}
