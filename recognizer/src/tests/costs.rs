//! Tests of costs: actions, additional costs, Show Off, Energy spent.

use crate::*;

#[test]
fn reads_cost_actions() {
	let (mighty, _, _) = parse_cost_action(
			"As an additional cost to play this, kill a friendly [Mighty] unit. (A unit is Mighty while it has 5+ Might.)",
		)
		.unwrap();
	assert!(matches!(mighty.action, Effect::Where { filter, .. } if filter.min_might == Some(5)));
	let (cost, discount, _) =
		parse_cost_action("As an additional cost to play this, kill a friendly unit.").unwrap();
	assert_eq!(
		cost,
		CostAction {
			action: Effect::Kill {
				target: TargetKind::FRIENDLY_UNIT
			},
			optional: false,
			any_number: false,
		}
	);
	assert!(discount.is_none());
	let (cost, _, _) =
		parse_cost_action("As an additional cost to play this, exhaust a friendly unit.").unwrap();
	assert_eq!(
		cost.action,
		Effect::Exhaust {
			target: TargetKind::FRIENDLY_UNIT
		}
	);
	let (cost, discount, _) = parse_cost_action(
		"You may kill a friendly unit as an additional cost to play me. If you do, I cost {2} less.",
	)
	.unwrap();
	assert!(cost.optional);
	assert_eq!(
		discount,
		Some(Discount {
			condition: Some(Check::PaidAdditional.into()),
			..Discount::new(2)
		})
	);
	let (cost, _, effect) = parse_cost_action(
			"As an additional cost to play this, you may exhaust a friendly unit. If you do, draw 2. Otherwise, draw 1.",
		)
		.unwrap();
	assert!(cost.optional);
	assert!(matches!(
		effect,
		Some(Effect::If {
			otherwise: Some(_),
			..
		})
	));
	// Not on one friendly object.
	assert!(parse_cost_action("As an additional cost to play this, kill a unit.").is_none());
}

#[test]
fn reads_show_off() {
	assert_eq!(
		show_off("a card with [Hidden]. (As you play me, you may reveal such a card from hand.)"),
		Some(ShowOff {
			what: None,
			filter: Some(TargetFilter {
				keyword: Some(Keyword::Hidden),
				..TargetFilter::NONE
			}),
		})
	);
	assert_eq!(
		show_off("a card with Energy cost {7} or more. (As you play this, …)"),
		Some(ShowOff {
			what: None,
			filter: Some(TargetFilter {
				min_energy: Some(7),
				..TargetFilter::NONE
			}),
		})
	);
	assert_eq!(
		show_off("a unit."),
		Some(ShowOff {
			what: Some(Chooses::Unit),
			filter: None,
		})
	);
	// "[Show Off] a Mech.": a card with that tag.
	assert_eq!(
		show_off("a Mech."),
		Some(ShowOff {
			what: None,
			filter: tag_filter("Mech"),
		})
	);
	assert_eq!(
		parse_effect("If you showed off a unit, deal damage equal to that unit's Might to a unit."),
		Some(Effect::If {
			condition: Check::ShowedOff.into(),
			effect: Box::new(Effect::Deal {
				amount: Amount::Shown {
					shown: ShownValue::Might
				},
				target: TargetKind::ANY_UNIT,
			}),
			otherwise: None,
		})
	);
	let triggers = parse_trigger(
		"When you play me, if you showed off a card, [Predict] equal to its Power cost, then draw 2.",
	)
	.unwrap();
	assert_eq!(triggers[0].condition, Some(Check::ShowedOff.into()));
	assert_eq!(
		triggers[0].effect,
		Effect::Then {
			steps: vec![
				Effect::Predict {
					count: Amount::Shown {
						shown: ShownValue::Power
					}
				},
				Effect::Draw { count: 2 },
			],
		}
	);
}

#[test]
fn reads_additional_costs() {
	let (cost, effect) =
		parse_additional("You may pay {1}[Fury] as an additional cost to play me.").unwrap();
	assert_eq!(cost.energy, 1);
	assert_eq!(cost.power, vec![Power::Domain(Domain::Fury)]);
	assert_eq!(effect, None);
	let (cost, effect) = parse_additional(
		"As you play me, you may pay [Calm] as an additional cost. If you do, draw 1.",
	)
	.unwrap();
	assert_eq!(cost.power, vec![Power::Domain(Domain::Calm)]);
	assert_eq!(effect, Some(Effect::Draw { count: 1 }));
	assert!(
		parse_additional("You may kill a friendly unit as an additional cost to play me.")
			.is_none()
	);
	let triggers =
		parse_trigger("When you play me, if you paid the additional cost, deal 2 to a unit.")
			.unwrap();
	assert_eq!(triggers[0].condition, Some(Check::PaidAdditional.into()));
	assert_eq!(
		parse_effect(
			"Deal 3 to a unit at a battlefield. If you paid the additional cost, deal 5 to it instead."
		),
		Some(Effect::If {
			condition: Check::PaidAdditional.into(),
			effect: Box::new(Effect::Deal {
				amount: Amount::Fixed(5),
				target: TargetKind::IT
			}),
			otherwise: Some(Box::new(Effect::Deal {
				amount: Amount::Fixed(3),
				target: TargetKind::ANY_UNIT_AT_BATTLEFIELD
			})),
		})
	);
}

#[test]
fn reads_energy_spent_on_spells() {
	let library = import_sets([r#"
- id: unl-004
  name: Prepared Neophyte
  type: Unit
  domains: [Fury]
  energy: 3
  might: 1
  text: "If you've spent :rb_energy_4: or more to play a spell this turn, I have +4 :rb_might:."
- id: unl-089
  name: "Jhin, Meticulous Killer"
  type: Unit
  domains: [Mind]
  energy: 4
  might: 4
  text: "If you've spent :rb_energy_4: or more to play a spell this turn, you may play me for :rb_rune_mind:."
- id: unl-211
  name: Forgotten Library
  type: Battlefield
  text: "While you control this battlefield, when you play a spell, if you spent :rb_energy_4: or more, [Predict]. (Look at the top card of your Main Deck. You may recycle it.)"
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	let spent = Condition::at_least(Count::SpellSpent, 4);
	let neophyte = card("rb:unl-004");
	assert!(!neophyte.partial);
	assert_eq!(neophyte.auras[0].conditions, vec![spent.clone()]);
	let jhin = card("rb:unl-089");
	assert!(!jhin.partial);
	assert_eq!(jhin.alternative_if, Some(spent));
	assert_eq!(
		jhin.alternative.as_ref().map(|cost| cost.power.clone()),
		Some(vec![Power::Domain(Domain::Mind)])
	);
	let forgotten = card("rb:unl-211");
	assert!(!forgotten.partial);
	assert!(matches!(forgotten.triggers[0].when.on, On::PlayerPlays(_)));
}
