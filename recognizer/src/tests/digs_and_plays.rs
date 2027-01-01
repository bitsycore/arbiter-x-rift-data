//! Tests of deck digs and plays by an effect.

use crate::*;

#[test]
fn reads_deck_dig() {
	let dig = |count, what, may, take, rest, reveal| {
		Some(Effect::Dig {
			here: false,
			might_over_it: None,
			opponent: false,
			they_reveal: false,
			count,
			what,
			filter: None,
			may,
			take,
			rest,
			reveal,
			reduce: 0,
		})
	};
	assert_eq!(
		parse_effect(
			"Look at the top 3 cards of your Main Deck. You may reveal a unit from among them and draw it. Recycle the rest."
		),
		dig(
			3,
			Some(Chooses::Unit),
			true,
			DigTake::Hand,
			DigRest::Recycle,
			false
		)
	);
	assert_eq!(
		parse_effect("Look at the top 2 cards of your Main Deck. Draw one and recycle the other."),
		dig(2, None, false, DigTake::Hand, DigRest::Recycle, false)
	);
	assert_eq!(
		parse_effect(
			"Look at the top 3 cards of your Main Deck. You may choose a card from among them and draw it. Put the rest into your trash."
		),
		dig(3, None, true, DigTake::Hand, DigRest::Trash, false)
	);
	assert_eq!(
		parse_effect(
			"Reveal the top 2 cards of your Main Deck. You may banish one, then play it. Recycle the rest."
		),
		dig(2, None, true, DigTake::Play, DigRest::Recycle, true)
	);
	let Some(Effect::Dig { what, filter, .. }) = parse_effect(
		"Look at the top 4 cards of your Main Deck. You may reveal from among them a unit or gear with Energy cost no more than {3} and with Power cost no more than [Rainbow] and draw it. Recycle the rest.",
	) else {
		panic!("dig with costs");
	};
	assert_eq!(what, Some(Chooses::UnitOrGear));
	assert_eq!(
		filter,
		Some(TargetFilter {
			max_energy: Some(3),
			max_power: Some(1),
			..TargetFilter::NONE
		})
	);
	let Some(Effect::Dig { filter, .. }) = parse_effect(
		"Look at the top 4 cards of your Main Deck. You may reveal a spell with Energy cost {4} or more from among them and draw it. Recycle the rest.",
	) else {
		panic!("dig with a minimum cost");
	};
	assert_eq!(filter.and_then(|filter| filter.min_energy), Some(4));
	assert_eq!(
		parse_effect("[Predict 3]."),
		Some(Effect::Predict {
			count: Amount::Fixed(3)
		})
	);
}

#[test]
fn reads_play_by_effect() {
	assert_eq!(
		parse_effect("Play a unit from your trash, ignoring its Energy cost."),
		Some(Effect::Play {
			or_base: false,
			here: false,
			under: None,
			target: TargetKind::TRASH_UNIT,
			cost: PlayCost::IgnoreEnergy,
			to_base: false,
			anywhere: false,
			recycle: false,
			same_place: false,
			to_yours: false,
			reduce: None,
		})
	);
	assert_eq!(
		parse_effect("Banish a friendly unit, then play it to base, ignoring its cost."),
		Some(Effect::Then {
			steps: vec![
				Effect::Put {
					target: TargetKind::FRIENDLY_UNIT,
					to: PutTo::Banishment,
				},
				Effect::Play {
					or_base: false,
					here: false,
					under: None,
					target: TargetKind::IT,
					cost: PlayCost::Ignore,
					to_base: true,
					anywhere: false,
					recycle: false,
					same_place: false,
					to_yours: false,
					reduce: None,
				},
			],
		})
	);
	// A token is not a card played from a zone.
	assert!(!matches!(
		parse_effect("Play a Gold gear token exhausted."),
		Some(Effect::Play { .. })
	));
}

#[test]
fn reads_attach_from_facedown() {
	let triggers =
		parse_trigger("When you play this from face down, attach it to a unit you control here.")
			.unwrap();
	assert_eq!(triggers[0].when, When::PLAYED_FROM_FACEDOWN);
	assert_eq!(
		triggers[0].effect,
		Effect::Equip {
			target: TargetKind::FRIENDLY_UNIT_HERE
		}
	);
	// "it" after another target is not the gear.
	assert_eq!(parse_effect("Attach it to me."), None);
}

#[test]
fn reads_facedown_plays_and_other_locations() {
	let triggers = parse_trigger(
			"When you play me from face down on your turn, you may move an enemy unit at a different location to my battlefield.",
		)
		.unwrap();
	assert_eq!(triggers[0].when, When::PLAYED_FROM_FACEDOWN);
	assert_eq!(triggers[0].condition, Some(!Check::NotYourTurn));
	assert!(triggers[0].optional);
	assert_eq!(
		triggers[0].effect,
		Effect::Move {
			target: TargetKind::new(Chooses::Unit, Side::Enemy, TargetPlace::Elsewhere, false),
			to: MoveTo::Here,
		}
	);
}
