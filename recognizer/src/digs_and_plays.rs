//! Deck digs and plays by an effect.

use super::*;

/// "Look at the top 3 cards of your Main Deck. You may reveal a unit from among them and draw
/// it. Recycle the rest.", "… Draw one and recycle the other.", "… Put the rest into your
/// trash.", "Reveal the top 2 cards of your Main Deck. You may banish one, then play it. Recycle the
/// rest." (rules: effect.dig).
pub(super) fn parse_dig(phrase: &str) -> Option<Effect> {
	let lower = phrase.to_ascii_lowercase();
	let lower = lower.trim().trim_end_matches('.');
	// "Reveal the top card of your Main Deck. If it's a spell, put it in your hand. Otherwise,
	// recycle it."
	if let Some(kind) = lower
		.strip_prefix("reveal the top card of your main deck. if it's a ")
		.and_then(|rest| {
			rest.strip_suffix(", put it in your hand. otherwise, recycle it")
				.or_else(|| rest.strip_suffix(", draw it. otherwise, recycle it"))
		}) {
		let (what, filter) = dig_kind(kind)?;
		return Some(Effect::Dig {
			here: false,
			might_over_it: None,
			opponent: false,
			they_reveal: false,
			count: 1,
			what,
			filter,
			may: false,
			take: DigTake::Hand,
			rest: DigRest::Recycle,
			reveal: true,
			reduce: 0,
		});
	}
	// "Reveal the top card of your Main Deck. If it's [Mighty], draw it. Otherwise, recycle it.": a
	// unit with 5 Might or more, as printed.
	if lower
		== "reveal the top card of your main deck. if it's [mighty], draw it. otherwise, recycle it"
	{
		return Some(Effect::Dig {
			here: false,
			might_over_it: None,
			opponent: false,
			they_reveal: false,
			count: 1,
			what: Some(Chooses::Unit),
			filter: Some(TargetFilter {
				min_might: Some(5),
				..TargetFilter::NONE
			}),
			may: false,
			take: DigTake::Hand,
			rest: DigRest::Recycle,
			reveal: true,
			reduce: 0,
		});
	}
	let (reveal, text) = match lower.strip_prefix("look at the top ") {
		Some(text) => (false, text),
		None => (true, lower.strip_prefix("reveal the top ")?),
	};
	let (count, text) = text.split_once(" cards of your main deck. ")?;
	let count = match count {
		"2" | "two" => 2,
		"3" | "three" => 3,
		"4" | "four" => 4,
		"5" | "five" => 5,
		_ => return None,
	};
	const RESTS: [(&str, DigRest); 5] = [
		(". then recycle the rest", DigRest::Recycle),
		(". recycle the rest", DigRest::Recycle),
		(" and recycle the other", DigRest::Recycle),
		(" and recycle the rest", DigRest::Recycle),
		(". put the rest into your trash", DigRest::Trash),
	];
	let (taking, rest) = RESTS
		.iter()
		.find_map(|(suffix, rest)| text.strip_suffix(suffix).map(|taking| (taking, *rest)))?;
	let (may, what, filter, take) = match taking {
		"draw one" | "put 1 into your hand" => (false, None, None, DigTake::Hand),
		"you may banish one, then play it" => (true, None, None, DigTake::Play),
		_ => {
			// "you may reveal a unit from among them and draw it", "you may reveal from among
			// them a unit or gear with … and draw it".
			let what = taking
				.strip_prefix("you may reveal ")
				.or_else(|| taking.strip_prefix("you may choose "))?;
			let what = what
				.strip_suffix(" from among them and draw it")
				.or_else(|| {
					what.strip_prefix("from among them ")
						.and_then(|what| what.strip_suffix(" and draw it"))
				})?;
			let what = what
				.strip_prefix("a ")
				.or_else(|| what.strip_prefix("an "))?;
			let (what, filter) = dig_kind(what)?;
			(true, what, filter, DigTake::Hand)
		}
	};
	Some(Effect::Dig {
		here: false,
		might_over_it: None,
		opponent: false,
		they_reveal: false,
		count,
		what,
		filter,
		may,
		take,
		rest,
		reveal,
		reduce: 0,
	})
}

/// The kind of card a dig takes and its cost conditions (lowercase): "unit", "card", "spell
/// with energy cost {4} or more", "unit or gear with energy cost no more than {3} and with
/// power cost no more than [rainbow]".
pub(super) fn dig_kind(text: &str) -> Option<(Option<Chooses>, Option<TargetFilter>)> {
	let (kind, conditions) = match text.split_once(" with ") {
		Some((kind, conditions)) => (kind, Some(conditions)),
		None => (text, None),
	};
	let what = match kind {
		"card" => None,
		"unit" => Some(Chooses::Unit),
		"gear" => Some(Chooses::Gear),
		"spell" => Some(Chooses::Spell),
		"unit or gear" => Some(Chooses::UnitOrGear),
		_ => return None,
	};
	let Some(conditions) = conditions else {
		return Some((what, None));
	};
	let mut filter = TargetFilter::NONE;
	let energy =
		|text: &str| -> Option<u32> { text.strip_prefix('{')?.strip_suffix('}')?.parse().ok() };
	for condition in conditions.split(" and ") {
		let condition = condition.trim_start_matches("with ");
		if let Some(rest) = condition.strip_prefix("energy cost no more than ") {
			filter.max_energy = Some(energy(rest)?);
		} else if let Some(rest) = condition
			.strip_prefix("energy cost ")
			.and_then(|rest| rest.strip_suffix(" or more"))
		{
			filter.min_energy = Some(energy(rest)?);
		} else {
			// "[rainbow]", "[rainbow][rainbow]": one per symbol.
			let rest = condition.strip_prefix("power cost no more than ")?;
			let symbols = rest.matches('[').count() as u32;
			if symbols == 0 || rest.matches(']').count() as u32 != symbols {
				return None;
			}
			filter.max_power = Some(symbols);
		}
	}
	Some((what, Some(filter)))
}

/// "Play a unit from your trash, ignoring its Energy cost.", "play it to base, ignoring its
/// cost", "play me to your base, ignoring my cost" (lowercase): a play started by the effect
/// (rules: play.by-effect).
pub(super) fn parse_play(lower: &str) -> Option<Effect> {
	let rest = lower.strip_prefix("play ")?;
	let (what, cost) = match rest.split_once(", ignoring ") {
		Some((what, ignored)) => (
			what,
			match ignored {
				"its cost" | "my cost" => PlayCost::Ignore,
				"its energy cost" | "my energy cost" => PlayCost::IgnoreEnergy,
				_ => return None,
			},
		),
		None => (rest, PlayCost::Pay),
	};
	let (what, to_base) = match what
		.strip_suffix(" to base")
		.or_else(|| what.strip_suffix(" to your base"))
	{
		Some(what) => (what, true),
		None => (what, false),
	};
	let target = match what {
		"it" => TargetKind::IT,
		"me" | "this" => TargetKind::ME,
		"a unit from your trash" => TargetKind::TRASH_UNIT,
		"a gear from your trash" => TargetKind::TRASH_GEAR,
		"a spell from your trash" => TargetKind::TRASH_SPELL,
		"a unit or gear from your trash" => TargetKind::TRASH_UNIT_OR_GEAR,
		_ => return None,
	};
	Some(Effect::Play {
		or_base: false,
		here: false,
		under: None,
		target,
		cost,
		to_base,
		anywhere: false,
		recycle: false,
		same_place: false,
		to_yours: false,
		reduce: None,
	})
}

/// "recycle another friendly unit to play a Mech from your trash. Reduce its Energy cost by the
/// Might of the unit you recycled.": the play only if the unit was recycled (rules:
/// effect.recycle, play.by-effect).
pub(super) fn recycle_to_play(text: &str) -> Option<Effect> {
	let lower = text.trim().trim_end_matches('.').to_ascii_lowercase();
	let (unit, rest) = lower.strip_prefix("recycle ")?.split_once(" to play a ")?;
	let (kind, reduce) = rest.split_once(" from your trash")?;
	let reduce = match reduce.trim_start_matches('.').trim() {
		"" => None,
		"reduce its energy cost by the might of the unit you recycled" => Some(Amount::Recycled {
			recycled: ShownValue::Might,
		}),
		_ => return None,
	};
	let unit = parse_target(unit)?;
	if unit.what != Chooses::Unit {
		return None;
	}
	let play = Effect::Play {
		or_base: false,
		here: false,
		under: None,
		target: TargetKind::TRASH_UNIT,
		cost: PlayCost::Pay,
		to_base: false,
		anywhere: false,
		recycle: false,
		same_place: false,
		to_yours: false,
		reduce,
	};
	let play = match kind {
		"unit" => play,
		tag => Effect::Where {
			filter: tag_filter(&capitalized(tag)?)?,
			effect: Box::new(play),
		},
	};
	Some(Effect::IfYouDo {
		cost: true,
		action: Box::new(Effect::Put {
			target: unit,
			to: PutTo::DeckBottom,
		}),
		effect: Box::new(play),
	})
}
