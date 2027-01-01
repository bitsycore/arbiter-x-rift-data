//! Tests of "each player" and a chosen player.

use crate::*;

#[test]
fn reads_each_player() {
	assert_eq!(
		parse_effect("Each player kills one of their units."),
		Some(Effect::EachPlayer {
			effect: Box::new(Effect::Kill {
				target: TargetKind::FRIENDLY_UNIT
			}),
			from_next: false,
			opponents: false,
		})
	);
	assert_eq!(
		parse_effect("Each player draws 1."),
		Some(Effect::EachPlayer {
			effect: Box::new(Effect::Draw { count: 1 }),
			from_next: false,
			opponents: false,
		})
	);
	assert!(matches!(
		parse_effect(
			"Starting with the next player, each player may return a unit to its owner's hand."
		),
		Some(Effect::EachPlayer {
			from_next: true,
			opponents: false,
			..
		})
	));
	assert!(matches!(
		parse_effect("Each player kills one of their gear."),
		Some(Effect::EachPlayer { .. })
	));
	assert!(matches!(
		parse_effect("Each player discards their hand, then draws 4."),
		Some(Effect::EachPlayer { .. })
	));
	// Not one instruction each player says.
	assert_eq!(
		parse_effect("Each player reveals the top card of their Main Deck."),
		None
	);
}

#[test]
fn reads_chosen_player() {
	let they = |text: &str| parse_effect(text);
	assert_eq!(
		they("Choose an opponent. They score 1 point."),
		Some(Effect::ChosenPlayer {
			side: Side::Enemy,
			effect: Box::new(Effect::Score { points: 1 }),
		})
	);
	assert_eq!(
		they("choose a player. They discard 1."),
		Some(Effect::ChosenPlayer {
			side: Side::Any,
			effect: Box::new(Effect::Discard { count: 1 }),
		})
	);
	assert_eq!(
		they("Choose an opponent. You and that player each draw 1."),
		Some(Effect::Then {
			steps: vec![
				Effect::Draw { count: 1 },
				Effect::ChosenPlayer {
					side: Side::Enemy,
					effect: Box::new(Effect::Draw { count: 1 }),
				},
			],
		})
	);
	// More than one sentence for "they", or a target to choose: not read.
	assert_eq!(
		they("Choose an opponent. They reveal their hand. Gain 1 XP."),
		None
	);
	assert_eq!(they("Choose a player. They kill a unit."), None);
}
