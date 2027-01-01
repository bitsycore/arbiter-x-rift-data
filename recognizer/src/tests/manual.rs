//! Tests of the hand-read lines of `manual.yaml`.

use crate::*;

#[test]
fn manual_texts_are_read_and_plain() {
	// Every entry of `manual.yaml` reads, and no text has reminder text (`manual_line` gets
	// lines with it stripped, so such a text could never match).
	let texts = manual_texts();
	assert!(texts.len() >= 160, "{} texts", texts.len());
	for text in &texts {
		assert!(manual_line(text).is_some(), "not matched: {text}");
		assert_eq!(strip_reminder(text), text, "reminder text in a text");
	}
	let unique: std::collections::BTreeSet<&String> = texts.iter().collect();
	assert_eq!(unique.len(), texts.len(), "a text written twice");
}

/// Every map of a value, whatever holds it.
fn maps<'a>(value: &'a serde_norway::Value, found: &mut Vec<&'a serde_norway::Mapping>) {
	use serde_norway::Value;
	match value {
		Value::Mapping(map) => {
			found.push(map);
			map.values().for_each(|value| maps(value, found));
		}
		Value::Sequence(list) => list.iter().for_each(|value| maps(value, found)),
		Value::Tagged(tagged) => maps(&tagged.value, found),
		_ => {}
	}
}

/// A unit token whose place the text does not name is chosen by its player (rules:
/// token.place): `here`, `there`, "base" in the text, or `choose`.
#[test]
fn a_token_with_no_place_named_asks_for_it() {
	use serde_norway::Value;
	let entries: Vec<Value> = serde_norway::from_str(include_str!("../../manual.yaml")).unwrap();
	let mut tokens = 0;
	for entry in &entries {
		let lines = serde_norway::to_string(&entry["lines"]).unwrap();
		let mut found = Vec::new();
		maps(&entry["gives"], &mut found);
		for map in found {
			let is = |key: &str| map.get(key).and_then(Value::as_bool) == Some(true);
			if map.get("do").and_then(Value::as_str) == Some("token")
				&& map["token"]["card_type"].as_str() == Some("unit")
			{
				tokens += 1;
				assert!(
					is("here") || is("there") || is("choose") || lines.contains("base"),
					"no place: {lines}"
				);
			}
		}
	}
	assert!(tokens > 10, "{tokens} tokens");
}
