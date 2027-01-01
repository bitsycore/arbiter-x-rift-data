//! Tests of single instructions: Might, banish, discard, buffs, counters, moves, swaps.

use crate::*;

#[test]
fn reads_might_floors_turn_keywords_and_target_filters() {
	assert_eq!(
		parse_effect("Give a unit -1 Might this turn, to a minimum of 1 Might. Draw 1."),
		Some(Effect::Then {
			steps: vec![
				Effect::Might {
					amount: -1,
					target: TargetKind::ANY_UNIT,
					minimum: 1
				},
				Effect::Draw { count: 1 },
			]
		})
	);
	assert_eq!(
		parse_effect("Give enemy units -3 Might this turn, to a minimum of 1 Might."),
		Some(Effect::Each {
			group: Query::units(Side::Enemy, TargetPlace::Board, false),
			effect: Box::new(Effect::Might {
				amount: -3,
				target: TargetKind::ANY_UNIT,
				minimum: 1
			}),
			weaker_than: None,
		})
	);
	assert_eq!(
		parse_effect("Give a unit [Assault 3] this turn. (+3 Might while it's an attacker.)"),
		Some(Effect::GiveKeywords {
			mine: false,
			activated: Vec::new(),
			amount: None,
			keywords: vec!["assault:3".into()],
			target: TargetKind::ANY_UNIT,
			lasting: false,
			cost_changes: Vec::new(),
			prohibitions: Vec::new(),
			triggers: Vec::new(),
		})
	);
	assert_eq!(
		parse_effect("Give a unit [Shield 3] and [Tank] this turn."),
		Some(Effect::GiveKeywords {
			mine: false,
			activated: Vec::new(),
			amount: None,
			keywords: vec!["shield:3".into(), "tank".into()],
			target: TargetKind::ANY_UNIT,
			lasting: false,
			cost_changes: Vec::new(),
			prohibitions: Vec::new(),
			triggers: Vec::new(),
		})
	);
	assert_eq!(
		parse_effect("Give me [Ganking] this turn."),
		Some(Effect::GiveKeywords {
			mine: false,
			activated: Vec::new(),
			amount: None,
			keywords: vec!["ganking".into()],
			target: TargetKind::ME,
			lasting: false,
			cost_changes: Vec::new(),
			prohibitions: Vec::new(),
			triggers: Vec::new(),
		})
	);
	// A keyword the engine cannot give for a turn, or a value it cannot read.
	assert_eq!(parse_effect("Give a unit [Temporary] this turn."), None);
	assert_eq!(
		parse_effect(
			"Give a gear [Temporary]. (Kill it at the start of its controller's Beginning Phase, before scoring.)"
		),
		Some(Effect::GiveKeywords {
			mine: false,
			activated: Vec::new(),
			amount: None,
			keywords: vec!["temporary".into()],
			target: TargetKind::ANY_GEAR,
			lasting: true,
			cost_changes: Vec::new(),
			prohibitions: Vec::new(),
			triggers: Vec::new(),
		})
	);
	assert_eq!(
		parse_effect("Give a unit [Assault] this turn equal to its Might."),
		None
	);
	assert_eq!(
		parse_effect("Return a unit at a battlefield with 3 Might or less to its owner's hand."),
		Some(Effect::Where {
			filter: TargetFilter {
				max_might: Some(3),
				domain: None,
				..TargetFilter::default()
			},
			effect: Box::new(Effect::bounce(TargetKind::ANY_UNIT_AT_BATTLEFIELD)),
		})
	);
	assert_eq!(
		parse_effect("Deal 4 to an enemy Calm ([Calm]) unit."),
		Some(Effect::Where {
			filter: TargetFilter {
				max_might: None,
				domain: Some(Domain::Calm),
				..TargetFilter::default()
			},
			effect: Box::new(Effect::Deal {
				amount: Amount::Fixed(4),
				target: TargetKind::ENEMY_UNIT
			}),
		})
	);
	// A filter needs a chosen unit.
	assert_eq!(parse_effect("Kill me with 3 Might or less."), None);
}

#[test]
fn reads_banish_and_recycle() {
	let put = |target, to| Some(Effect::Put { target, to });
	assert_eq!(
		parse_single("Banish an enemy unit."),
		put(TargetKind::ENEMY_UNIT, PutTo::Banishment)
	);
	assert_eq!(
		parse_single("Banish this."),
		put(TargetKind::ME, PutTo::Banishment)
	);
	assert_eq!(
		parse_single("Banish a unit from your trash."),
		put(TargetKind::TRASH_UNIT, PutTo::Banishment)
	);
	assert_eq!(
		parse_single("Recycle me."),
		put(TargetKind::ME, PutTo::DeckBottom)
	);
	// A spell may banish itself (its only "me").
	assert!(
		!Effect::Then {
			steps: vec![
				Effect::Draw { count: 1 },
				Effect::Put {
					target: TargetKind::ME,
					to: PutTo::Banishment
				}
			]
		}
		.needs_source()
	);
}

#[test]
fn reads_discards() {
	let (cost, discount, _) = parse_cost_action(
		"As you play me, you may discard a card as an additional cost. If you do, reduce my cost by {2}.",
	)
	.unwrap();
	assert!(cost.optional);
	assert_eq!(
		cost.action,
		Effect::DiscardCard {
			target: TargetKind::CARD_IN_HAND
		}
	);
	assert_eq!(discount.unwrap().energy, 2);
	let triggers = parse_trigger("When you discard me, you may pay [Fury] to play me.").unwrap();
	assert_eq!(triggers[0].when, When::DISCARDED);
	assert!(matches!(
		&triggers[0].effect,
		Effect::Pay { effect, .. } if matches!(**effect, Effect::Play { target: TargetKind::ME, cost: PlayCost::Ignore, .. })
	));
	let triggers = parse_trigger("When this is played, discarded, or killed, draw 1.").unwrap();
	assert_eq!(triggers.len(), 3);
	assert_eq!(
		parse_effect(
			"Discard 1. Deal its Energy cost as damage to a unit at a battlefield. (Ignore its Power cost.)"
		),
		Some(Effect::Then {
			steps: vec![
				Effect::Discard { count: 1 },
				Effect::Deal {
					amount: Amount::Discarded {
						discarded: ShownValue::Energy
					},
					target: TargetKind::ANY_UNIT_AT_BATTLEFIELD,
				},
			]
		})
	);
	let ability =
		parse_activated("Recycle 1 from your trash: Give me +1 Might this turn.").unwrap();
	assert_eq!(ability.recycle, 1);
	let effect = parse_effect("Give a unit at a battlefield or a gear [Temporary].").unwrap();
	assert!(matches!(effect, Effect::Where { filter, .. } if filter.units_at_battlefield));
	let triggers =
		parse_trigger("When you defend here, you may move a friendly unit here to base.").unwrap();
	assert!(!triggers[0].effect.needs_source_beyond_here());
}

#[test]
fn reads_buffs() {
	// "Spend my buff: Choose one you've not chosen this turn —": one ability per mode.
	let modes = parse_activated_modes(
			"Spend my buff: Choose one you've not chosen this turn — • Deal 2 to a unit at a battlefield. • Ready me.",
		)
		.unwrap();
	assert_eq!(modes.len(), 2);
	assert!(
		modes
			.iter()
			.all(|mode| mode.spend_buff && mode.once_per_turn)
	);
	let triggers = parse_trigger("When you conquer here, you may spend a buff to draw 1.").unwrap();
	assert_eq!(
		triggers[0].effect,
		Effect::IfYouDo {
			action: Box::new(Effect::SpendBuff),
			effect: Box::new(Effect::Draw { count: 1 }),
			cost: true,
		}
	);
	assert!(triggers[0].optional);
	let triggers = parse_trigger(
		"When you buff a friendly unit, you may pay [Body] and exhaust this to ready it.",
	)
	.unwrap();
	assert_eq!(triggers[0].when, When::FRIENDLY_UNIT_BUFFED);
	assert_eq!(
		parse_effect("Buffs give an additional +1 Might to friendly units this turn."),
		Some(Effect::BuffsGiveMore { amount: 1 })
	);
	let aura = parse_aura("Other buffed friendly units at my battlefield have +2 Might.").unwrap();
	assert!(aura.to.other && aura.to.filter.buffed && aura.to.place == TargetPlace::Here);
}

#[test]
fn reads_ready_runes_and_end_of_turn() {
	assert_eq!(
		parse_effect("Ready up to 2 runes."),
		Some(Effect::ReadyRunes {
			up_to: true,
			count: Some(2),
			domains: Vec::new(),
		})
	);
	assert_eq!(
		parse_effect("Ready your runes."),
		Some(Effect::ReadyRunes {
			up_to: false,
			count: None,
			domains: Vec::new(),
		})
	);
	assert_eq!(
		parse_trigger("When you conquer here, ready 2 runes at the end of this turn.").unwrap()[0]
			.effect,
		Effect::AtEndOfTurn {
			effect: Box::new(Effect::ReadyRunes {
				up_to: false,
				count: Some(2),
				domains: Vec::new(),
			})
		}
	);
	assert_eq!(
		parse_effect("Ready a friendly unit. Kill it at end of turn."),
		Some(Effect::Then {
			steps: vec![
				Effect::Ready {
					target: TargetKind::FRIENDLY_UNIT
				},
				Effect::AtEndOfTurn {
					effect: Box::new(Effect::Kill {
						target: TargetKind::IT
					})
				},
			],
		})
	);
}

#[test]
fn reads_might_of_killed() {
	assert_eq!(
		parse_effect(
			"Kill a friendly unit. If you do, give +Might equal to its Might to another friendly unit this turn."
		),
		Some(Effect::IfYouDo {
			cost: false,
			action: Box::new(Effect::Kill {
				target: TargetKind::FRIENDLY_UNIT
			}),
			effect: Box::new(Effect::DoubleMight {
				target: TargetKind::FRIENDLY_UNIT,
				of: Some(TargetKind::IT)
			})
		})
	);
}

#[test]
fn reads_return_gear() {
	assert_eq!(
		parse_effect("Return a gear to its owner's hand."),
		Some(Effect::bounce(TargetKind::ANY_GEAR))
	);
}

#[test]
fn reads_extra_turn() {
	assert_eq!(
		parse_effect("Take a turn after this one. Banish this."),
		Some(Effect::Then {
			steps: vec![
				Effect::ExtraTurn,
				Effect::Put {
					target: TargetKind::ME,
					to: PutTo::Banishment
				},
			],
		})
	);
}

#[test]
fn reads_reveal_hand() {
	let pick = |what: Option<Chooses>, filter: Option<TargetFilter>, take| {
		Some(Effect::ChosenPlayer {
			side: Side::Enemy,
			effect: Box::new(Effect::RevealHand {
				again: false,
				what,
				filter,
				may: false,
				take: Some(take),
			}),
		})
	};
	assert_eq!(
		parse_effect(
			"Choose an opponent. They reveal their hand. Choose a non-unit card from it, and recycle that card."
		),
		pick(
			None,
			Some(TargetFilter {
				not_type: Some(CardType::Unit),
				..TargetFilter::NONE
			}),
			DigTake::Recycle
		)
	);
	assert_eq!(
		parse_effect(
			"Choose an opponent. They reveal their hand and you choose a Mind ([Mind]) card from it. They recycle that card."
		),
		pick(
			None,
			Some(TargetFilter {
				domain: Some(Domain::Mind),
				..TargetFilter::NONE
			}),
			DigTake::Recycle
		)
	);
	assert_eq!(
		parse_effect(
			"choose an opponent. They reveal their hand. Choose a card from it, and they discard that card."
		),
		pick(None, None, DigTake::Discard)
	);
	assert_eq!(
		parse_effect(
			"Choose an opponent. They reveal their hand. You can look at their facedown cards this turn. Gain 1 XP."
		),
		Some(Effect::Then {
			steps: vec![
				Effect::ChosenPlayer {
					side: Side::Enemy,
					effect: Box::new(Effect::Then {
						steps: vec![
							Effect::RevealHand {
								again: false,
								what: None,
								filter: None,
								may: false,
								take: None,
							},
							Effect::LookFacedown,
						],
					}),
				},
				Effect::GainXp { amount: 1 },
			],
		})
	);
}

#[test]
fn reads_might_swaps() {
	assert_eq!(
		parse_effect("Swap the Mights of two units at the same battlefield this turn."),
		Some(Effect::SwapMight {
			target: TargetKind::ANY_UNIT_AT_BATTLEFIELD,
		})
	);
}

#[test]
fn reads_counters() {
	assert_eq!(
		parse_effect("Counter an enemy spell or ability that chooses a friendly unit or gear."),
		Some(Effect::Counter {
			target: TargetKind::ENEMY_SPELL_OR_ABILITY_ON_FRIENDLY,
			to_hand: false,
			unless_pays: 0,
			chooses: None,
		})
	);
	assert_eq!(
		parse_effect("Counter a spell."),
		Some(Effect::Counter {
			target: TargetKind::ANY_SPELL,
			to_hand: false,
			unless_pays: 0,
			chooses: None,
		})
	);
	assert_eq!(
		parse_effect("Counter a spell that costs no more than {4} and no more than [Rainbow]."),
		Some(Effect::Where {
			filter: TargetFilter {
				max_energy: Some(4),
				max_power: Some(1),
				..TargetFilter::default()
			},
			effect: Box::new(Effect::Counter {
				target: TargetKind::ANY_SPELL,
				to_hand: false,
				unless_pays: 0,
				chooses: None,
			}),
		})
	);
	assert_eq!(
		parse_effect("Counter a spell with Power cost [Rainbow][Rainbow] or more."),
		Some(Effect::Where {
			filter: TargetFilter {
				min_power: Some(2),
				..TargetFilter::default()
			},
			effect: Box::new(Effect::Counter {
				target: TargetKind::ANY_SPELL,
				to_hand: false,
				unless_pays: 0,
				chooses: None,
			}),
		})
	);
	assert_eq!(
		parse_effect(
			"Counter a spell. Return it to its owner's hand instead of putting it in their trash."
		),
		Some(Effect::Counter {
			target: TargetKind::ANY_SPELL,
			to_hand: true,
			unless_pays: 0,
			chooses: None,
		})
	);
	// rules: counter.unless.
	assert_eq!(
		parse_effect("Counter a spell unless its controller pays {2}."),
		Some(Effect::Counter {
			target: TargetKind::ANY_SPELL,
			to_hand: false,
			unless_pays: 2,
			chooses: None,
		})
	);
}

#[test]
fn reads_moves() {
	assert_eq!(
		parse_effect("Move an enemy unit."),
		Some(Effect::Move {
			target: TargetKind::ENEMY_UNIT,
			to: MoveTo::Chosen,
		})
	);
	assert_eq!(
		parse_effect("Move a friendly unit and ready it."),
		Some(Effect::Then {
			steps: vec![
				Effect::Move {
					target: TargetKind::FRIENDLY_UNIT,
					to: MoveTo::Chosen,
				},
				Effect::Ready {
					target: TargetKind::IT
				},
			]
		})
	);
	// Yasuo, Unforgiven and The Syren.
	assert_eq!(
		parse_effect("Move a friendly unit to or from your base."),
		Some(Effect::Move {
			target: TargetKind::FRIENDLY_UNIT,
			to: MoveTo::ToOrFromBase,
		})
	);
	assert_eq!(
		parse_effect("Move a friendly unit at a battlefield to your base."),
		Some(Effect::Move {
			target: TargetKind::FRIENDLY_UNIT_AT_BATTLEFIELD,
			to: MoveTo::Base,
		})
	);
	assert_eq!(
		parse_effect("Move a friendly unit here to base."),
		Some(Effect::Move {
			target: TargetKind::FRIENDLY_UNIT_HERE,
			to: MoveTo::Base,
		})
	);
	let triggers = parse_trigger(
		"When I move to a battlefield, you may move an enemy unit to that battlefield.",
	)
	.unwrap();
	assert_eq!(
		triggers[0].effect,
		Effect::Move {
			target: TargetKind::ENEMY_UNIT,
			to: MoveTo::Here,
		}
	);
	assert!(triggers[0].optional);
	// Yasuo, Windrider: a move trigger that counts the moves this turn.
	let triggers = parse_trigger("The third time I move in a turn, you score 1 point.").unwrap();
	assert_eq!(triggers[0].when, When::MOVE);
	assert_eq!(triggers[0].effect, Effect::Score { points: 1 });
	assert_eq!(
		triggers[0].condition,
		Some(
			Check::Moves {
				at_least: false,
				who: Subject::Me,
				times: 3,
			}
			.into()
		)
	);
	// Lulu, Whimsical: "have …'s base Might become N this turn".
	let triggers =
		parse_trigger("When I move, you may have another unit's base Might become 4 this turn.")
			.unwrap();
	assert!(triggers[0].optional);
	assert_eq!(
		triggers[0].effect,
		Effect::BaseMight {
			amount: Amount::Fixed(4),
			target: TargetKind::OTHER_UNIT,
		}
	);
	// The destination is chosen as the trigger goes on the chain.
	let triggers = parse_trigger("When you play this, you may move an enemy unit.").unwrap();
	assert_eq!(
		triggers[0].effect,
		Effect::Move {
			target: TargetKind::ENEMY_UNIT,
			to: MoveTo::Chosen,
		}
	);
	assert!(triggers[0].optional);
}

#[test]
fn reads_place_swaps() {
	let triggers = parse_trigger(
			"When you play me, you may choose a friendly unit. Move me to its location and it to my original location.",
		)
		.unwrap();
	assert!(triggers[0].optional);
	assert_eq!(
		triggers[0].effect,
		Effect::SwapPlaces {
			target: TargetKind::FRIENDLY_UNIT,
			other: None,
			either: None,
		}
	);
}

#[test]
fn reads_disempower_or_kill() {
	let triggers = parse_trigger(
			"When you play me, if you control 7 or more runes, choose an enemy gear. If it's [Empowered], disempower it. Otherwise, kill it.",
		)
		.unwrap();
	assert!(triggers[0].condition.is_some());
	assert_eq!(
		triggers[0].effect,
		Effect::If {
			condition: Check::Empowered { who: Subject::It }.into(),
			effect: Box::new(Effect::Disempower {
				target: TargetKind::ENEMY_GEAR
			}),
			otherwise: Some(Box::new(Effect::Kill {
				target: TargetKind::ENEMY_GEAR
			})),
		}
	);
}

#[test]
fn reads_bombs_to_a_battlefield() {
	let library = import_sets([r#"
- id: rad-094
  name: Explosimian
  type: Unit
  domains: [Chaos]
  energy: 6
  might: 6
  text: "When I hold, play three Bomb gear tokens to a single battlefield. (They have [Deploy]. When each dies, deal 2 to an enemy there and kill your other Bombs there.)"
- id: rad-096
  name: Satchel Charge
  type: Spell
  domains: [Chaos]
  energy: 3
  power: 1
  text: "[Action] (Play on your turn or in showdowns.)\nMove a friendly unit, then play a Bomb gear token to a battlefield. (It has [Deploy]. When it dies, deal 2 to an enemy there and kill your other Bombs there.)"
- id: rad-023
  name: "Ziggs, Short-Fused"
  type: Unit
  domains: [Fury]
  energy: 5
  power: 1
  might: 5
  text: "When you play me, play a Bomb gear token to a battlefield. (It has [Deploy]. When it dies, deal 2 to an enemy there and kill your other Bombs there.)\nAbilities of friendly gear deal 1 Bonus Damage."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	let explosimian = card("rb:rad-094");
	assert!(!explosimian.partial);
	assert_eq!(explosimian.triggers[0].when, When::HOLD);
	assert!(matches!(
		&explosimian.triggers[0].effect,
		Effect::AtBattlefield { apart: true, effect, .. }
			if matches!(&**effect, Effect::Token { count: 3, here: true, token, .. } if *token == TokenSpec::bomb())
	));
	let satchel = card("rb:rad-096");
	assert!(!satchel.partial);
	assert!(satchel.effect.as_ref().unwrap().battlefield_apart());
	let ziggs = card("rb:rad-023");
	assert!(!ziggs.partial);
	assert!(ziggs.has_keyword(Keyword::GearBonusDamage));
}
