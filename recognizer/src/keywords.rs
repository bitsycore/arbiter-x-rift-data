//! Printed keywords, reminder text and keywords given this turn.

use super::*;

/// Keywords the engine implements, as printed: every `Keyword` with a printed name, and Level.
pub(super) fn printed_keywords() -> impl Iterator<Item = &'static str> {
	Keyword::ALL
		.into_iter()
		.filter_map(Keyword::printed)
		.chain(["Level"])
}

/// Splits a leading `[Keyword N]` off `line`: (keyword, value, rest).
pub(super) fn leading_keyword(line: &str) -> Option<(&str, Option<u32>, &str)> {
	let inner = line.strip_prefix('[')?;
	let end = inner.find(']')?;
	let label = &inner[..end];
	let rest = inner[end + 1..].trim_start();
	let (name, value) = match label.rsplit_once(' ') {
		Some((name, value)) if value.chars().all(|ch| ch.is_ascii_digit()) => {
			(name, value.parse().ok())
		}
		_ => (label, None),
	};
	Some((name, value, rest))
}

/// Is `rest` only reminder text, like `(I must be assigned combat damage first.)`?
pub(super) fn only_reminder(rest: &str) -> bool {
	let rest = rest.trim();
	let rest = rest.strip_suffix('.').unwrap_or(rest);
	rest.is_empty() || (rest.starts_with('(') && rest.ends_with(')'))
}

/// Splits "a unit [assault 3] and [tank] this turn" (lowercase, after "give ") into who gets
/// the keywords and the keywords, without their first bracket.
pub(super) fn keywords_this_turn(rest: &str) -> Option<(&str, &str)> {
	rest.strip_suffix(" this turn")?
		.split_once(" [")
		.filter(|(_, keywords)| !keywords.contains("might"))
}

/// "[assault 3] and [tank]" (lowercase) as engine keywords: `assault:3`, `tank`. Only the
/// keywords that mean something on a unit for a turn.
pub(super) fn turn_keywords(text: &str) -> Option<Vec<String>> {
	text.split(" and ")
		.map(|part| {
			let inner = part.trim().strip_prefix('[')?.strip_suffix(']')?;
			let (name, value) = match inner.split_once(' ') {
				Some((name, value)) => (name, Some(value.parse::<u32>().ok()?)),
				None => (inner, None),
			};
			let valued = matches!(name, "assault" | "shield");
			if !valued && (value.is_some() || !matches!(name, "tank" | "ganking" | "backline")) {
				return None;
			}
			Some(match value {
				Some(value) => format!("{name}:{value}"),
				None => name.to_string(),
			})
		})
		.collect()
}

/// Drops trailing reminder text: `Draw 1. (When I die, get the effect.)` → `Draw 1.`.
pub(super) fn strip_reminder(text: &str) -> &str {
	let mut text = text.trim();
	while text.ends_with(')') {
		match text.rfind('(') {
			Some(index) => text = text[..index].trim_end(),
			None => break,
		}
	}
	text
}

/// `[Repeat] {2}[Mind] (reminder)` / `[Flow] {3} (reminder)`: the keyword and its cost.
pub(super) fn cost_keyword(line: &str) -> Option<(&str, Cost)> {
	let (name, None, rest) = leading_keyword(line)? else {
		return None;
	};
	if !matches!(name, "Repeat" | "Flow") {
		return None;
	}
	let cost = parse_cost(strip_reminder(rest))?;
	Some((name, cost))
}

/// "The first time I move each turn, …" and "Once each turn, when …, …" as the plain trigger
/// ("When I move, …"), to be marked once per turn.
pub(super) fn once_per_turn(line: &str) -> Option<String> {
	let line = line.trim();
	if let Some(rest) = line.strip_prefix("Once each turn, when ") {
		return Some(format!("When {rest}"));
	}
	let rest = line.strip_prefix("The first time ")?;
	let (event, effect) = rest.split_once(" each turn, ")?;
	// "I move" -> "When I move".
	Some(format!("When {event}, {effect}"))
}
