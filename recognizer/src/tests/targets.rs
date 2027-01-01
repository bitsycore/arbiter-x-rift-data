//! Tests of targets: gear, owners and controllers, places.

use crate::*;

#[test]
fn reads_gear_targets_may_and_its_controller() {
	assert_eq!(
		parse_effect("Kill a gear."),
		Some(Effect::Kill {
			target: TargetKind::ANY_GEAR
		})
	);
	assert_eq!(
		parse_effect("You may kill a gear. Draw 1."),
		Some(Effect::Then {
			steps: vec![
				Effect::May {
					effect: Box::new(Effect::Kill {
						target: TargetKind::ANY_GEAR
					}),
				},
				Effect::Draw { count: 1 },
			]
		})
	);
	assert_eq!(
		parse_effect("Kill a gear. Its controller draws 2."),
		Some(Effect::Then {
			steps: vec![
				Effect::Kill {
					target: TargetKind::ANY_GEAR
				},
				Effect::ItsController {
					effect: Box::new(Effect::Draw { count: 2 }),
					owner: false,
				},
			]
		})
	);
	assert_eq!(
		parse_effect("Kill an enemy Chaos ([Chaos]) unit or gear."),
		Some(Effect::Where {
			filter: TargetFilter {
				max_might: None,
				domain: Some(Domain::Chaos),
				..TargetFilter::default()
			},
			effect: Box::new(Effect::Kill {
				target: TargetKind::ENEMY_UNIT_OR_GEAR
			}),
		})
	);
	let gold = parse_effect(
		"Kill a gear. Its controller plays a Gold gear token exhausted. (It has \"[Reaction][>] Kill this, Exhaust: [Add] [Rainbow].\")",
	);
	assert!(
		matches!(&gold, Some(Effect::Then { steps }) if matches!(&steps[1], Effect::ItsController { effect, .. } if matches!(**effect, Effect::Token { ready: Some(false), .. })))
	);
	// Gear are only killed or readied; "its controller" needs a chosen target first.
	assert_eq!(parse_effect("Deal 2 to a gear."), None);
	assert_eq!(parse_effect("Draw 1. Its controller draws 2."), None);
	// "You may" needs something to leave out.
	assert_eq!(parse_effect("You may draw 1."), None);
	assert_eq!(
		parse_effect(
			"Give a friendly unit +1 Might this turn. It can't be chosen by enemy spells and abilities this turn."
		),
		Some(Effect::Then {
			steps: vec![
				Effect::Might {
					amount: 1,
					target: TargetKind::FRIENDLY_UNIT,
					minimum: 0
				},
				Effect::GiveKeywords {
					mine: false,
					activated: Vec::new(),
					amount: None,
					keywords: Vec::new(),
					target: TargetKind::IT,
					lasting: false,
					cost_changes: Vec::new(),
					prohibitions: vec![Prohibition::me(Act::BeChosen)],
					triggers: Vec::new(),
				},
			]
		})
	);
	// "It" alone refers to nothing.
	assert_eq!(parse_effect("Kill it."), None);
	assert_eq!(
		parse_effect("Draw 1. It can't be chosen by enemy spells and abilities this turn."),
		None
	);
	assert_eq!(
		parse_effect("You may kill up to one gear. Draw 1."),
		Some(Effect::Then {
			steps: vec![
				Effect::May {
					effect: Box::new(Effect::Kill {
						target: TargetKind::ANY_GEAR
					}),
				},
				Effect::Draw { count: 1 },
			]
		})
	);
}

#[test]
fn reads_its_owner() {
	assert_eq!(
		parse_effect(
			"Return a friendly unit to its owner's hand. Its owner channels 1 rune exhausted."
		),
		Some(Effect::Then {
			steps: vec![
				Effect::bounce(TargetKind::FRIENDLY_UNIT),
				Effect::ItsController {
					effect: Box::new(Effect::Channel {
						count: 1,
						exhausted: true
					}),
					owner: true,
				},
			],
		})
	);
}

#[test]
fn reads_crowded_battlefields() {
	let triggers = parse_trigger(
			"When you play me, choose a battlefield. If there are 4 or more units there, you may return an enemy unit there to its owner's hand.",
		)
		.unwrap();
	assert_eq!(triggers[0].when, When::PLAYED);
	assert_eq!(
		triggers[0].effect,
		Effect::May {
			effect: Box::new(Effect::Where {
				filter: TargetFilter {
					min_units_there: Some(4),
					..TargetFilter::default()
				},
				effect: Box::new(Effect::bounce(TargetKind::ENEMY_UNIT_AT_BATTLEFIELD)),
			}),
		}
	);
}

#[test]
fn reads_a_unit_at_a_base() {
	// Curtain Call: "• Deal 3 to a unit at a base." (its Repeat costs and fresh modes are
	// checked by the pack build).
	match parse_effect("Deal 3 to a unit at a base.") {
		Some(Effect::Deal { target, .. }) => assert_eq!(target.place, TargetPlace::Base),
		other => panic!("{other:?}"),
	}
}
