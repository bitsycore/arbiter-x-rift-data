//! Token effects.

use super::*;

/// "a 1 Might Recruit unit token here", "two 1 Might Bird unit tokens with [deflect] to your
/// base", "a ready 3 Might Sprite unit token with [temporary]", "a Gold gear token exhausted"
/// (lowercase, after "play ").
pub(super) fn parse_token(text: &str) -> Option<Effect> {
	let (count, rest) = text.split_once(' ')?;
	let count = match count {
		"a" | "an" | "one" => 1,
		"two" => 2,
		"three" => 3,
		"four" => 4,
		_ => return None,
	};
	let mut rest = rest.trim();
	// "Tentacle unit tokens from Bilgewater": the region is the token's usual tag (rule 187).
	if let Some((before, region)) = rest.rsplit_once(" from ")
		&& !region.contains(' ')
	{
		rest = before;
	}
	// "a Bomb gear token to a battlefield", "three … to a single battlefield": a battlefield
	// chosen for it (rules: token.bomb).
	let mut chosen = false;
	for suffix in [" to a battlefield", " to a single battlefield"] {
		if let Some(before) = rest.strip_suffix(suffix) {
			rest = before;
			chosen = true;
		}
	}
	let mut here = chosen;
	// No place named: the player chooses (rules: token.place).
	let mut named = chosen;
	for (suffix, at) in [
		(" here", true),
		(" to your base", false),
		(" in your base", false),
		(" into your base", false),
		(" at your base", false),
	] {
		if let Some(before) = rest.strip_suffix(suffix) {
			rest = before;
			here = at;
			named = true;
			break;
		}
	}
	let mut ready = None;
	if let Some(before) = rest.strip_suffix(" exhausted") {
		rest = before;
		ready = Some(false);
	}
	if let Some(after) = rest.strip_prefix("ready ") {
		rest = after;
		ready = Some(true);
	}
	let mut keywords = Vec::new();
	if let Some((before, with)) = rest.split_once(" with ") {
		rest = before;
		for part in with.split(" and ") {
			let name = part.trim().strip_prefix('[')?.strip_suffix(']')?;
			if !printed_keywords().any(|keyword| keyword.eq_ignore_ascii_case(name)) {
				return None;
			}
			keywords.push(name.to_string());
		}
	}
	let rest = rest
		.strip_suffix(" tokens")
		.or_else(|| rest.strip_suffix(" token"))?;
	let title = |name: &str| {
		name.split(' ')
			.map(|word| {
				let mut chars = word.chars();
				chars
					.next()
					.map(|first| first.to_uppercase().chain(chars).collect::<String>())
					.unwrap_or_default()
			})
			.collect::<Vec<_>>()
			.join(" ")
	};
	let token = if let Some(name) = rest.strip_suffix(" gear") {
		TokenSpec {
			name: title(name),
			card_type: CardType::Gear,
			might: 0,
			keywords,
			triggers: Vec::new(),
		}
	} else {
		let (might, name) = rest.strip_suffix(" unit")?.split_once(" might ")?;
		// "a {1} Might Tentacle": a Might printed with the Energy symbol.
		let might = might.trim_start_matches('{').trim_end_matches('}');
		TokenSpec {
			name: title(name),
			card_type: CardType::Unit,
			might: might.parse().ok()?,
			keywords,
			triggers: Vec::new(),
		}
	};
	// Only tokens whose abilities the engine knows (rule 187): Gold among the gear; units
	// without abilities of their own, and Shadow Clone with its trigger (Reflection copies).
	let mut token = token;
	let known = match token.card_type {
		CardType::Gear if token.name == "Bomb" && token.keywords.is_empty() => {
			token = TokenSpec::bomb();
			true
		}
		CardType::Gear => token.name == "Gold",
		_ if token.name == "Shadow Clone" => {
			token.triggers = parse_trigger(
				"When I attack, you may banish a unit from your trash. If you do, give me [Assault 4] this turn.",
			)?;
			true
		}
		_ => matches!(
			token.name.as_str(),
			"Recruit" | "Sprite" | "Sand Soldier" | "Mech" | "Bird" | "Tentacle"
		),
	};
	if !known {
		return None;
	}
	let choose = !named && token.card_type == CardType::Unit;
	let played = Effect::Token {
		token,
		count,
		here,
		there: false,
		choose,
		ready,
		per: None,
		ready_first: 0,
	};
	Some(if chosen {
		Effect::AtBattlefield {
			with_your_units: false,
			apart: true,
			enemy: false,
			effect: Box::new(played),
		}
	} else {
		played
	})
}
