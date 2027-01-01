//! Costs: discounts, additional costs, costs that are actions, paid prefixes.

use super::*;

/// "I cost {1} less for each card in your trash.", "This costs {2} less if you control a Mech.",
/// "If an opponent's score is within 3 points of the Victory Score, this costs {2} less.",
/// "[Legion] — I cost {2} less.", "[Level 6][>] I cost {4}[Calm][Calm] less instead.", "…, to a
/// minimum of {1}.": a reduction of the card's own cost.
pub(super) fn parse_discount(line: &str) -> Option<Discount> {
	let mut text = strip_reminder(line).trim().trim_end_matches('.').trim();
	let mut legion = false;
	let mut level = None;
	if let Some((name, value, rest)) = leading_keyword(text) {
		match (name, value) {
			("Legion", None) => legion = true,
			("Level", Some(value)) => level = Some(value),
			_ => return None,
		}
		text = rest
			.trim_start_matches("[>]")
			.trim_start_matches(['—', '-', ' '])
			.trim();
	}
	let lower = text.to_ascii_lowercase();
	// "If …, this costs …": the condition first.
	let (mut condition, start) = match lower.strip_prefix("if ") {
		Some(rest) => {
			let (head, _) = rest.split_once(", ")?;
			(
				Some(parse_condition(&text[3..3 + head.len()])?),
				3 + head.len() + 2,
			)
		}
		None => (None, 0),
	};
	let body = &text[start..];
	let lower = &lower[start..];
	// "Reduce my cost by {1} for each …" reads as "I cost {1} less for each …".
	let (after, cost, tail) = match lower.strip_prefix("reduce my cost by ") {
		Some(after) => {
			let (cost, _) = after.split_once(" for each ")?;
			(after, cost, &after[cost.len() + 1..])
		}
		None => {
			let after = ["i cost ", "this costs "]
				.iter()
				.find_map(|prefix| lower.strip_prefix(prefix))?;
			let (cost, tail) = after.split_once(" less")?;
			(after, cost, tail)
		}
	};
	let cost_start = body.len() - after.len();
	let cost = parse_cost(&body[cost_start..cost_start + cost.len()])?;
	if legion {
		condition = gated(condition, Check::Legion);
	}
	if let Some(xp) = level {
		condition = gated(condition, Check::Level { xp });
	}
	let mut discount = Discount {
		energy: cost.energy,
		power: cost.power,
		..Discount::new(0)
	};
	let mut tail = tail.trim();
	if let Some(rest) = tail.strip_suffix(", to a minimum of {1}") {
		discount.minimum = 1;
		tail = rest.trim();
	}
	if tail == "instead" {
		discount.instead = true;
		tail = "";
	}
	if let Some(rest) = tail.strip_prefix("for each ") {
		discount.per = Some(parse_count(rest)?);
		tail = "";
	}
	// "I cost {2} less to play from anywhere other than your hand." (rules: cost.discount)
	if tail == "to play from anywhere other than your hand" && condition.is_none() {
		condition = Some(!Check::PlayedFromHand);
		tail = "";
	}
	if let Some(rest) = tail.strip_prefix("if ") {
		if condition.is_some() {
			return None;
		}
		// The original case: tags are capitalized ("if you control a Mech").
		condition = Some(parse_condition(same_span(lower, rest, body))?);
		tail = "";
	}
	if !tail.is_empty() {
		return None;
	}
	discount.condition = condition;
	Some(discount)
}

/// Parses a run of cost symbols: `{1}[Mind][Rainbow]` (Energy, then Power of a domain or any).
pub(super) fn parse_cost(mut text: &str) -> Option<Cost> {
	let mut cost = Cost::default();
	text = text.trim();
	if text.is_empty() {
		return None;
	}
	while !text.is_empty() {
		if let Some(rest) = text.strip_prefix('{') {
			let (amount, rest) = rest.split_once('}')?;
			cost.energy += amount.parse::<u32>().ok()?;
			text = rest;
		} else {
			let (symbol, rest) = text.strip_prefix('[')?.split_once(']')?;
			cost.power.push(match symbol {
				"Rainbow" => Power::Any,
				name => Power::Domain(domain(name)?),
			});
			text = rest;
		}
	}
	Some(cost)
}

/// "As an additional cost to play this, kill a friendly unit.", "You may return a friendly gear
/// to its owner's hand as an additional cost to play me. If you do, I cost {2} less." (rules:
/// cost.action): the action, and the discount paying it gives, if written.
pub(super) fn parse_cost_action(
	line: &str,
) -> Option<(CostAction, Option<Discount>, Option<Effect>)> {
	let line = strip_reminder(line).trim();
	let (cost_line, rest) = match line.split_once(". ") {
		Some((cost_line, rest)) => (cost_line, Some(rest.trim_end_matches('.'))),
		None => (line.trim_end_matches('.'), None),
	};
	let lower = cost_line.to_ascii_lowercase();
	let (action, optional) = if let Some(action) = lower
		.strip_prefix("as an additional cost to play this, ")
		.or_else(|| lower.strip_prefix("as an additional cost to play me, "))
	{
		// "As an additional cost to play this, you may exhaust a friendly unit."
		match action.strip_prefix("you may ") {
			Some(action) => (action.to_string(), true),
			None => (action.to_string(), false),
		}
	} else {
		// "As you play me, you may discard a card as an additional cost."
		let after = lower
			.strip_prefix("as you play me, ")
			.or_else(|| lower.strip_prefix("as you play this, "))
			.unwrap_or(&lower);
		let after = after.strip_prefix("you may ")?;
		let action = after
			.strip_suffix(" as an additional cost to play me")
			.or_else(|| after.strip_suffix(" as an additional cost to play this"))
			.or_else(|| after.strip_suffix(" as an additional cost"))?;
		(action.to_string(), true)
	};
	// "kill a friendly [Mighty] unit": 5 Might or more.
	let (action, mighty) = match action.strip_suffix("friendly [mighty] unit") {
		Some(head) => (format!("{head}friendly unit"), true),
		None => (action, false),
	};
	// An action on one chosen friendly object: kill, exhaust, return to hand, or a card of the
	// hand to discard (rules: discard).
	let action = if action == "discard a card" || action == "discard 1" {
		Effect::DiscardCard {
			target: TargetKind::CARD_IN_HAND,
		}
	} else if let Some(rest) = action.strip_prefix("exhaust ") {
		Effect::Exhaust {
			target: chosen_kind(rest)?,
		}
	} else {
		match parse_one(&action)? {
			effect @ (Effect::Kill { .. }
			| Effect::Put {
				to: PutTo::Hand, ..
			}) => effect,
			_ => return None,
		}
	};
	let kind = action.target_kind()?;
	if kind.selector().whose != Side::Friendly {
		return None;
	}
	let action = if mighty {
		Effect::Where {
			filter: TargetFilter {
				min_might: Some(5),
				..TargetFilter::NONE
			},
			effect: Box::new(action),
		}
	} else {
		action
	};
	let (discount, effect) = match rest {
		None => (None, None),
		// "If you do, I cost {2} less.", "If you do, reduce my cost by {2}."
		Some(rest)
			if rest.starts_with("If you do, I cost {")
				|| rest.starts_with("If you do, reduce my cost by {") =>
		{
			let amount = rest
				.strip_prefix("If you do, I cost {")
				.and_then(|rest| rest.strip_suffix("} less"))
				.or_else(|| {
					rest.strip_prefix("If you do, reduce my cost by {")
						.and_then(|rest| rest.strip_suffix('}'))
				})?;
			let discount = Discount {
				condition: Some(Check::PaidAdditional.into()),
				..Discount::new(amount.parse().ok()?)
			};
			(Some(discount), None)
		}
		// A spell: "If you do, draw 2. Otherwise, draw 1."
		Some(rest) => {
			let rest = rest.strip_prefix("If you do, ")?;
			let (paid, otherwise) = match rest.split_once(". Otherwise, ") {
				Some((paid, otherwise)) => (paid, Some(otherwise)),
				None => (rest, None),
			};
			let effect = Effect::If {
				condition: Check::PaidAdditional.into(),
				effect: Box::new(parse_effect(paid)?),
				otherwise: match otherwise {
					Some(otherwise) => Some(Box::new(parse_effect(otherwise)?)),
					None => None,
				},
			};
			(None, Some(effect))
		}
	};
	Some((
		CostAction {
			any_number: false,
			action,
			optional,
		},
		discount,
		effect,
	))
}

/// "You may pay [Calm] as an additional cost to play me.", "As you play this, you may pay [Body]
/// as an additional cost. If you do, draw 1.": the cost and what paying it does, if written
/// on the same line.
pub(super) fn parse_additional(line: &str) -> Option<(Cost, Option<Effect>)> {
	let line = strip_reminder(line).trim();
	let (cost_line, rest) = match line.split_once(". ") {
		Some((cost_line, rest)) => (cost_line, Some(rest)),
		None => (line.trim_end_matches('.'), None),
	};
	let lower = cost_line.to_ascii_lowercase();
	let cost_text = if let Some(after) = lower
		.strip_prefix("as you play this, you may pay ")
		.or_else(|| lower.strip_prefix("as you play me, you may pay "))
	{
		let len = after.strip_suffix(" as an additional cost")?.len();
		&cost_line[cost_line.len() - after.len()..][..len]
	} else {
		let after = lower.strip_prefix("you may pay ")?;
		let len = after
			.strip_suffix(" as an additional cost to play me")
			.or_else(|| after.strip_suffix(" as an additional cost to play this"))?
			.len();
		&cost_line["you may pay ".len()..][..len]
	};
	let cost = parse_cost(cost_text)?;
	let effect = match rest {
		None => None,
		// "If you do, draw 1."
		Some(rest) => {
			let lower = rest.to_ascii_lowercase();
			let effect = lower.strip_prefix("if you do, ")?;
			Some(parse_effect(&rest[rest.len() - effect.len()..])?)
		}
	};
	Some((cost, effect))
}

/// "pay {1}[Fury] to ", "exhaust me to ", "pay {1} and exhaust this to " (as written): the cost
/// of a "you may … to …" and the rest.
pub(super) fn paid_prefix(text: &str) -> Option<(u32, Vec<Power>, bool, &str)> {
	for exhaust_me in ["exhaust me to ", "exhaust this to "] {
		if let Some(rest) = text.strip_prefix(exhaust_me) {
			return Some((0, Vec::new(), true, rest));
		}
	}
	// "exhaust me and pay [Rainbow] to ".
	if let Some((cost, rest)) = text
		.strip_prefix("exhaust me and pay ")
		.and_then(|rest| rest.split_once(" to "))
		&& let Some(cost) = parse_cost(cost)
	{
		return Some((cost.energy, cost.power, true, rest));
	}
	let rest = text.strip_prefix("pay ")?;
	let (cost, rest, exhaust) = match rest.split_once(" and exhaust this to ") {
		Some((cost, rest)) => (cost, rest, true),
		None => match rest.split_once(" and exhaust me to ") {
			Some((cost, rest)) => (cost, rest, true),
			None => {
				let (cost, rest) = rest.split_once(" to ")?;
				(cost, rest, false)
			}
		},
	};
	let cost = parse_cost(cost)?;
	Some((cost.energy, cost.power, exhaust, rest))
}
