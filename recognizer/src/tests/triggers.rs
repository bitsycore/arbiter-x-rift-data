//! Tests of trigger openings and what they watch.

use crate::*;

#[test]
fn watch_openings_read_word_by_word() {
	let whens = |text: &str| {
		watch_opening(text)
			.map(|(whens, length, _)| {
				assert_eq!(&text[length..], "draw 1.");
				whens
			})
			.unwrap_or_default()
	};
	assert_eq!(
		whens("when a friendly unit dies, draw 1."),
		vec![When::FRIENDLY_UNIT_DIES]
	);
	assert_eq!(
		whens("when another friendly unit dies, draw 1."),
		vec![When::OTHER_FRIENDLY_UNIT_DIES]
	);
	assert_eq!(
		whens("when an enemy unit here dies, draw 1."),
		vec![When::ENEMY_UNIT_DIES_HERE]
	);
	assert_eq!(
		whens("when one or more friendly units die, draw 1."),
		vec![When::FRIENDLY_UNITS_DIE]
	);
	assert_eq!(
		whens("when one or more enemy units die, draw 1."),
		vec![When::ENEMY_UNITS_DIE]
	);
	assert_eq!(
		whens("when a friendly unit attacks or defends, draw 1."),
		vec![
			When::watch(On::Attack, TargetKind::FRIENDLY_UNIT),
			When::watch(On::Defend, TargetKind::FRIENDLY_UNIT)
		]
	);
	assert_eq!(
		whens("when one or more friendly units attack here, draw 1."),
		vec![When::together(
			On::Attack,
			TargetKind::new(Chooses::Unit, Side::Friendly, TargetPlace::Here, false)
		)]
	);
	let stunned = whens("when a stunned enemy unit dies, draw 1.");
	assert_eq!(stunned.len(), 1);
	assert_eq!(stunned[0].who, TargetKind::ENEMY_UNIT);
	assert!(stunned[0].filter.stunned);
	assert_eq!(
		whens("when another unit you control moves, draw 1."),
		vec![When::watch(
			On::Move,
			TargetKind::new(Chooses::Unit, Side::Friendly, TargetPlace::Board, true)
		)]
	);
	// The source's own openings are read elsewhere.
	assert!(whens("when it dies, draw 1.").is_empty());
	assert!(whens("when a friendly unit scores, draw 1.").is_empty());
}

#[test]
fn reads_would_die() {
	let saved = Effect::Then {
		steps: vec![
			Effect::Heal {
				target: TargetKind::IT,
			},
			Effect::Exhaust {
				target: TargetKind::IT,
			},
			Effect::recall(TargetKind::IT),
		],
	};
	assert_eq!(
		parse_effect(
			"Choose a friendly unit. The next time it would die this turn, heal it, exhaust it, and recall it instead."
		),
		Some(Effect::InsteadOfDying {
			target: TargetKind::FRIENDLY_UNIT,
			effect: Box::new(saved.clone()),
		})
	);
	assert_eq!(
		parse_effect(
			"Deal 3 to a unit at a battlefield. If it would die this turn, banish it instead."
		),
		Some(Effect::Then {
			steps: vec![
				Effect::Deal {
					amount: Amount::Fixed(3),
					target: TargetKind::ANY_UNIT_AT_BATTLEFIELD,
				},
				Effect::InsteadOfDying {
					target: TargetKind::IT,
					effect: Box::new(Effect::Put {
						target: TargetKind::IT,
						to: PutTo::Banishment,
					}),
				},
			]
		})
	);
	let angel = parse_replacement(
		"If I would die, kill Guardian Angel instead. Heal me, exhaust me, and recall me.",
		"Guardian Angel",
		true,
	)
	.unwrap();
	assert!(angel.attached);
	assert_eq!(
		angel.instead,
		Effect::Then {
			steps: [
				vec![Effect::Kill {
					target: TargetKind::ME
				}],
				match saved {
					Effect::Then { steps } => steps,
					_ => unreachable!(),
				}
			]
			.concat()
		}
	);
	let ward = parse_replacement(
			"The next time a friendly unit would die, kill this instead. Recall that unit exhausted. (Send it to base. This isn't a move.)",
			"Zhonya's",
			false,
		)
		.unwrap();
	assert_eq!(ward.who, TargetKind::FRIENDLY_UNIT);
	assert_eq!(
		ward.instead,
		Effect::Then {
			steps: vec![
				Effect::Kill {
					target: TargetKind::ME
				},
				Effect::recall(TargetKind::IT),
				Effect::Exhaust {
					target: TargetKind::IT
				},
			]
		}
	);
}

#[test]
fn reads_opponent_play_triggers() {
	let triggers = parse_trigger(
			"When an opponent plays a unit while I'm at a battlefield, [Stun] it. They can't move it this turn.",
		)
		.unwrap();
	assert_eq!(
		triggers[0].when,
		When::opponent_plays(PlayFilter {
			card_type: Some(CardType::Unit),
			..PlayFilter::default()
		})
	);
	assert_eq!(
		triggers[0].condition,
		Some(
			Check::AtBattlefield {
				who: Subject::Me,
				controlled: false,
			}
			.into()
		)
	);
	assert_eq!(
		triggers[0].effect,
		Effect::Then {
			steps: vec![
				Effect::Stun {
					target: TargetKind::IT
				},
				Effect::GiveKeywords {
					mine: false,
					activated: Vec::new(),
					amount: None,
					keywords: Vec::new(),
					target: TargetKind::IT,
					lasting: false,
					cost_changes: Vec::new(),
					prohibitions: vec![Prohibition::me(Act::Move)],
					triggers: Vec::new(),
				},
			],
		}
	);
	assert_eq!(
		given_it_effect("It can't move this turn."),
		Some(Effect::GiveKeywords {
			mine: false,
			activated: Vec::new(),
			amount: None,
			keywords: Vec::new(),
			target: TargetKind::IT,
			lasting: false,
			cost_changes: Vec::new(),
			prohibitions: vec![Prohibition::me(Act::Move)],
			triggers: Vec::new(),
		})
	);
}

#[test]
fn reads_threatened_units() {
	assert_eq!(
		parse_effect(
			"Choose a friendly unit that's in combat with an enemy Fury ([Fury]) unit or that's being chosen by an enemy Fury spell. Give it +4 Might this turn."
		),
		Some(Effect::Where {
			filter: TargetFilter {
				threatened_by: Some(Domain::Fury),
				..TargetFilter::default()
			},
			effect: Box::new(Effect::Might {
				amount: 4,
				target: TargetKind::FRIENDLY_UNIT,
				minimum: 0
			}),
		})
	);
}

#[test]
fn reads_paid_triggers() {
	let one = |line: &str| {
		let triggers = parse_trigger(line).expect(line);
		assert_eq!(triggers.len(), 1, "{line}");
		triggers.into_iter().next().unwrap()
	};
	let trigger = one("When I conquer, you may pay {1} to return me to my owner's hand.");
	assert_eq!(trigger.when, When::CONQUER);
	assert!(trigger.optional);
	assert_eq!(
		trigger.effect,
		Effect::Pay {
			xp: 0,
			energy: 1,
			power: Vec::new(),
			exhaust: false,
			effect: Box::new(Effect::bounce(TargetKind::ME)),
		}
	);
	let trigger = one("When you or an ally hold, you may exhaust me to draw 1.");
	assert_eq!(trigger.when, When::HOLD);
	assert_eq!(
		trigger.effect,
		Effect::Pay {
			xp: 0,
			energy: 0,
			power: Vec::new(),
			exhaust: true,
			effect: Box::new(Effect::Draw { count: 1 }),
		}
	);
	let trigger = one("When you play a unit, you may pay {1}[Fury] and exhaust this to draw 1.");
	assert_eq!(
		trigger.effect,
		Effect::Pay {
			xp: 0,
			energy: 1,
			power: vec![Power::Domain(Domain::Fury)],
			exhaust: true,
			effect: Box::new(Effect::Draw { count: 1 }),
		}
	);
}

#[test]
fn reads_entering_ready() {
	let condition = |line: &str| {
		parse_enter_ready(line).map(|aura| {
			assert!(aura.to.is_me() && aura.grant.keywords == ["enters-ready"]);
			aura.conditions
		})
	};
	assert_eq!(
		condition("I enter ready if you control no other units."),
		Some(vec![Check::NoOtherUnits.into()])
	);
	assert_eq!(
		condition("If an opponent controls a battlefield, I enter ready."),
		Some(vec![Check::OpponentControlsBattlefield.into()])
	);
	assert_eq!(
		condition("If you have two or fewer cards in your hand, I enter ready."),
		Some(vec![Condition::at_most(Count::CardsInHand, 2)])
	);
	assert_eq!(
		condition("I enter ready if you have two or more other units in your base."),
		Some(vec![Condition::at_least(Count::OtherUnitsInBase, 2)])
	);
	assert_eq!(
		condition("I enter ready if you control another Mech."),
		Some(vec![Check::AnotherTag { tag: "Mech".into() }.into()])
	);
	assert_eq!(
		condition("If your score is not within 3 points of the Victory Score, I enter ready."),
		Some(vec![Check::NotNearVictory { within: 3 }.into()])
	);
	assert_eq!(
		condition("I enter ready if you showed off."),
		Some(vec![Check::ShowedOff.into()])
	);
	let level = parse_aura("[Level 3][>] I have +1 Might and enter ready.").unwrap();
	assert_eq!(level.conditions, [Check::Level { xp: 3 }.into()]);
	assert_eq!(level.grant.might, 1);
	assert_eq!(level.grant.keywords, ["enters-ready"]);
}

#[test]
fn reads_another_unit_played_and_exhausted_buffs() {
	assert!(you_play("when you play another unit, buff me.").is_some());
	assert!(matches!(
		parse_effect("Buff an exhausted friendly unit."),
		Some(Effect::Where { .. })
	));
}
