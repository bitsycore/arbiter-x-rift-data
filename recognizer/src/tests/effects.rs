//! Tests of effects that hold effects: times, then, if, choices, at a battlefield.

use crate::*;

#[test]
fn recognizes_the_new_blocks() {
	assert_eq!(
		parse_effect("Kill an enemy unit at a battlefield."),
		Some(Effect::Kill {
			target: TargetKind::ENEMY_UNIT_AT_BATTLEFIELD
		})
	);
	assert_eq!(
		parse_effect("Ready me."),
		Some(Effect::Ready {
			target: TargetKind::ME
		})
	);
	assert_eq!(
		parse_effect("Give me +2 Might this turn."),
		Some(Effect::Might {
			amount: 2,
			target: TargetKind::ME,
			minimum: 0
		})
	);
	assert_eq!(
		parse_effect("Draw 1. (When I die, get the effect.)"),
		Some(Effect::Draw { count: 1 })
	);
	let move_trigger = parse_trigger("When I move, draw 1.").unwrap();
	assert_eq!(move_trigger[0].when, When::MOVE);
	let arrive = parse_trigger("When I move to a battlefield, gain 2 XP.").unwrap();
	assert_eq!(arrive[0].when, When::MOVE_TO_BATTLEFIELD);
	let gear = parse_trigger("When you play this, draw 1.").unwrap();
	assert_eq!(gear[0].when, When::PLAYED);
	assert_eq!(
		parse_effect("Buff another friendly unit. (If it doesn't have a buff, it gets one.)"),
		Some(Effect::GiveBuff {
			target: TargetKind::OTHER_FRIENDLY_UNIT
		})
	);
	assert_eq!(
		parse_effect("[Buff] all units here."),
		Some(Effect::Each {
			group: Query::units(Side::Any, TargetPlace::Here, false),
			effect: Box::new(Effect::GiveBuff {
				target: TargetKind::ANY_UNIT
			}),
			weaker_than: None,
		})
	);
	assert_eq!(
		parse_effect("Ready another unit."),
		Some(Effect::Ready {
			target: TargetKind::OTHER_UNIT
		})
	);
	assert_eq!(
		parse_effect("Channel 1 rune exhausted."),
		Some(Effect::Channel {
			count: 1,
			exhausted: true
		})
	);
	assert_eq!(
		parse_effect("Channel 2 runes exhausted and draw 1."),
		Some(Effect::Then {
			steps: vec![
				Effect::Channel {
					count: 2,
					exhausted: true
				},
				Effect::Draw { count: 1 }
			]
		})
	);
	assert_eq!(
		parse_effect("Return this to its owner's hand."),
		Some(Effect::bounce(TargetKind::ME))
	);
	let dies = parse_trigger("[Deathknell] — Draw 1. (When I die, get the effect.)").unwrap();
	assert_eq!(dies[0].when, When::DIES);
	let ability = parse_activated("{1}, Exhaust: [Reaction] — Draw 1.").unwrap();
	assert_eq!(
		(ability.energy, ability.exhaust, ability.reaction),
		(1, true, true)
	);
	assert_eq!(ability.effect, Effect::Draw { count: 1 });
	let ability = parse_activated("Spend 3 XP, Exhaust: Draw 1.").unwrap();
	assert_eq!((ability.xp, ability.exhaust), (3, true));
	assert_eq!(
		parse_effect("[Burn 3]."),
		Some(Effect::Burn {
			unit: None,
			count: 3
		})
	);
	let aura = parse_aura("I have +1 Might for each friendly gear.").unwrap();
	assert_eq!(
		(aura.to.is_me(), aura.grant.might, aura.per),
		(true, 1, Some(Count::Gear))
	);
	assert!(parse_aura("I have +1 Might for each of your [Mighty] units.").is_none());
	assert_eq!(
		parse_effect("Gain 1 XP for each friendly unit."),
		Some(Effect::Times {
			count: Amount::Count(Count::Units),
			effect: Box::new(Effect::GainXp { amount: 1 })
		})
	);
	let landed =
		parse_trigger("When you play me to a battlefield, deal 2 to an enemy unit here.").unwrap();
	assert_eq!(
		(landed[0].when, landed[0].condition.clone()),
		(
			When::PLAYED,
			Some(
				Check::AtBattlefield {
					who: Subject::Me,
					controlled: false,
				}
				.into()
			)
		)
	);
	let won =
		parse_trigger("When I win a combat, draw 1. (I win if I remain after combat.)").unwrap();
	assert_eq!(won[0].when, When::WIN_COMBAT);
	let second = parse_trigger(
		"When you play your second card in a turn, give me +2 Might this turn and ready me.",
	)
	.unwrap();
	assert!(matches!(second[0].when.on, On::YouPlay(_)));
	assert_eq!(
		second[0].condition,
		Some(Condition::exactly(Count::CardsPlayed, 2))
	);
	assert_eq!(
		parse_condition("you control 4 or fewer runes"),
		Some(Condition::at_most(Count::Runes, 4))
	);
	assert_eq!(
		parse_condition("you control two or more gear"),
		Some(Condition::at_least(Count::Gear, 2))
	);
	assert_eq!(
		parse_effect("You score 1 point."),
		Some(Effect::Score { points: 1 })
	);
	assert_eq!(
		parse_effect("Return a unit or gear from your trash to your hand."),
		Some(Effect::bounce(TargetKind::TRASH_UNIT_OR_GEAR))
	);
	// Own cost reductions.
	let discount = parse_discount(
		"I cost {1} less for each card you've played this turn, to a minimum of {1}.",
	)
	.unwrap();
	assert_eq!(
		(discount.energy, discount.per, discount.minimum),
		(1, Some(Count::CardsPlayed), 1)
	);
	let discount = parse_discount("[Level 6][>] I cost {4}[Calm][Calm] less instead.").unwrap();
	assert_eq!(
		(discount.condition, discount.instead, discount.power.len()),
		(Some(Check::Level { xp: 6 }.into()), true, 2)
	);
	assert!(parse_discount("This costs {2} less if you control a Mech.").is_some());
	assert_eq!(
		parse_discount("I cost {2} less to play from anywhere other than your hand.")
			.unwrap()
			.condition,
		Some(!Condition::from(Check::PlayedFromHand))
	);
	// Resource abilities: the speed before the cost, or "[Add]" right after the speed.
	for line in [
		"[Reaction][>] Exhaust: [Add] {1}. (Abilities that add resources can't be reacted to.)",
		"Exhaust: [Reaction] — [Add] [Fury]. (Abilities that add resources can't be reacted to.)",
	] {
		let ability = parse_activated(line).unwrap();
		assert!(ability.reaction && ability.exhaust);
		assert!(matches!(ability.effect, Effect::Add { .. }));
	}
	let ability = parse_activated("{1}[Mind][Rainbow], Exhaust: Draw 1.").unwrap();
	assert_eq!(ability.energy, 1);
	assert_eq!(ability.power, vec![Power::Domain(Domain::Mind), Power::Any]);
	let (name, cost) = cost_keyword(
		"[Repeat] {2}[Mind] (You may pay the additional cost to repeat this spell's effect.)",
	)
	.unwrap();
	assert_eq!(name, "Repeat");
	assert_eq!(
		(cost.energy, cost.power),
		(2, vec![Power::Domain(Domain::Mind)])
	);
	assert!(cost_keyword("[Flow] (You may play it from your trash.)").is_none());
	let grant = parse_grant_line("I have +2 Might and [Ganking]. (I can move.)").unwrap();
	assert_eq!(
		(grant.might, grant.keywords),
		(2, vec!["ganking".to_string()])
	);
	let grant = parse_grant_line("I have [Deflect], [Ganking], and [Shield].").unwrap();
	assert_eq!(grant.keywords, vec!["deflect", "ganking", "shield"]);
	assert!(parse_grant_line("I have +1 Might for each gear.").is_none());
	let all_here = |effect| Effect::Each {
		group: Query::units(Side::Enemy, TargetPlace::Here, false),
		effect: Box::new(effect),
		weaker_than: None,
	};
	assert_eq!(
		parse_effect("Deal 2 to all enemy units here."),
		Some(all_here(Effect::Deal {
			amount: Amount::Fixed(2),
			target: TargetKind::ANY_UNIT
		}))
	);
	assert_eq!(
		parse_effect("Give friendly units +1 Might this turn."),
		Some(Effect::Each {
			group: Query::units(Side::Friendly, TargetPlace::Board, false),
			effect: Box::new(Effect::Might {
				amount: 1,
				target: TargetKind::ANY_UNIT,
				minimum: 0
			}),
			weaker_than: None,
		})
	);
	assert_eq!(
		parse_effect("Deal 3 to a unit at a battlefield. Draw 1."),
		Some(Effect::Then {
			steps: vec![
				Effect::Deal {
					amount: Amount::Fixed(3),
					target: TargetKind::ANY_UNIT_AT_BATTLEFIELD
				},
				Effect::Draw { count: 1 }
			]
		})
	);
	assert_eq!(
		parse_effect(
			"Ready a friendly unit. It deals damage equal to its Might to an enemy unit at a battlefield."
		),
		Some(Effect::Then {
			steps: vec![
				Effect::Ready {
					target: TargetKind::FRIENDLY_UNIT
				},
				Effect::Deal {
					amount: Amount::MightOf {
						might_of: TargetKind::IT
					},
					target: TargetKind::ENEMY_UNIT_AT_BATTLEFIELD
				}
			]
		})
	);
	assert_eq!(
		parse_effect("Deal damage equal to my Might to all enemy units here."),
		Some(all_here(Effect::Deal {
			amount: Amount::MightOf {
				might_of: TargetKind::ME
			},
			target: TargetKind::ANY_UNIT
		}))
	);
	// Each instruction chooses its own target, in order.
	assert_eq!(
		parse_effect("Deal 1 to a unit. Stun a unit.").map(|effect| effect.slots().len()),
		Some(2)
	);
	assert_eq!(
		parse_effect("Deal 1 to a unit. Stun a unit. Kill a unit.")
			.map(|effect| effect.slots().len()),
		Some(3)
	);
	// A destination per move (rules: effect.move.destination).
	assert_eq!(
		parse_effect("Move a friendly unit, then move an enemy unit.")
			.map(|effect| effect.destination_slots()),
		Some(vec![0, 1])
	);
	assert_eq!(
		parse_effect(
			"Choose a friendly unit and an enemy unit. They deal damage equal to their Mights to each other."
		),
		Some(Effect::Trade {
			target: TargetKind::FRIENDLY_UNIT,
			other: TargetKind::ENEMY_UNIT
		})
	);
	assert_eq!(
		parse_effect("Choose two units. They deal damage equal to their Mights to each other."),
		Some(Effect::Trade {
			target: TargetKind::ANY_UNIT,
			other: TargetKind::ANY_UNIT
		})
	);
	assert_eq!(
		parse_effect(
			"Choose an enemy unit at a battlefield. We deal damage equal to our Mights to each other."
		),
		Some(Effect::Trade {
			target: TargetKind::ME,
			other: TargetKind::ENEMY_UNIT_AT_BATTLEFIELD
		})
	);
	assert_eq!(
		parse_effect("Return a friendly unit and an enemy unit to their owners' hands."),
		Some(Effect::Then {
			steps: vec![
				Effect::bounce(TargetKind::FRIENDLY_UNIT),
				Effect::bounce(TargetKind::ENEMY_UNIT)
			]
		})
	);
	let slots = |text: &str| parse_effect(text).map(|effect| effect.slots());
	let pair = slots("Give two friendly units each +1 Might this turn.").unwrap();
	assert!(pair.len() == 2 && pair[0] == pair[1] && !pair[0].optional);
	let up_to = slots("Deal 6 to each of up to two units.").unwrap();
	assert!(up_to.len() == 2 && up_to.iter().all(|slot| slot.optional));
	let then = parse_effect(
			"Give a friendly unit +3 Might this turn. Then choose an enemy unit. They deal damage equal to their Mights to each other.",
		)
		.unwrap();
	assert_eq!(then.slots().len(), 2);
	// Triggered abilities ask each target in turn.
	let both = parse_trigger(
		"When you play me, return another friendly unit and an enemy unit to their owners' hands.",
	)
	.unwrap();
	assert_eq!(both[0].effect.slots().len(), 2);
	let aura = parse_aura("Your Mechs have [Shield].").unwrap();
	assert_eq!(
		(
			aura.to.tags.first().map(String::as_str),
			aura.grant.keywords
		),
		(Some("Mech"), vec!["shield".to_string()])
	);
	let aura = parse_aura("Other friendly units have +1 Might here.").unwrap();
	assert!(aura.to.other && aura.to.place == TargetPlace::Here && aura.grant.might == 1);
	// "Other" is no tag.
	let aura = parse_aura("Other units enter ready.").unwrap();
	assert!(aura.to.other && aura.to.whose == Side::Any && aura.to.tags.is_empty());
	let aura = parse_aura("[Level 6][>] I have +2 Might and [Ganking].").unwrap();
	assert!(aura.to.is_me() && aura.grant.might == 2);
	assert_eq!(aura.conditions, [Check::Level { xp: 6 }.into()]);
	let aura = parse_aura("Your tokens enter ready.").unwrap();
	assert!(aura.to.filter.token && aura.grant.keywords == ["enters-ready"]);
	assert!(parse_aura("I enter ready.").is_none());
	let aura = parse_aura("While I'm attacking or defending alone, I have +2 Might.").unwrap();
	assert!(aura.to.is_me() && aura.grant.might == 2 && aura.conditions.len() == 2);
	let aura = parse_aura("While I'm buffed, I have an additional +1 Might.").unwrap();
	assert_eq!(aura.conditions, [Check::Buffed { who: Subject::Me }.into()]);
	assert_eq!(aura.grant.might, 1);
	let aura = parse_aura("While you have 8+ runes, I have +4 Might.").unwrap();
	assert_eq!(aura.conditions, [Condition::at_least(Count::Runes, 8)]);
	let aura =
		parse_aura("While I'm at a battlefield, your other units here have [Deflect].").unwrap();
	assert!(aura.to.other && aura.to.place == TargetPlace::Here);
	assert!(parse_aura("While I'm [Mighty], I have [Deflect].").is_none());
	let aura = parse_aura("Units here have +1 Might. (This includes attackers.)").unwrap();
	assert!(
		aura.to.whose == Side::Any && aura.to.place == TargetPlace::Here && aura.grant.might == 1
	);
	let aura = parse_aura("Champion units here have +1 Might.").unwrap();
	assert!(aura.to.filter.champion && aura.to.whose == Side::Any);
	let aura = parse_aura("Units here with [Tank] have +1 Might.").unwrap();
	assert_eq!(aura.to.filter.keyword, Some(Keyword::Tank));
	let aura = parse_aura("Bird, Cat, Dog, Poro, and Ivern units here have +1 Might.").unwrap();
	assert_eq!(aura.to.tags, ["Bird", "Cat", "Dog", "Poro", "Ivern"]);
	// Counted ("for each"): see the counted aura test.
	assert!(
		parse_aura("I have +1 Might for each friendly gear.")
			.is_some_and(|aura| aura.per.is_some())
	);
	let recruit = |count, here| Effect::Token {
		token: TokenSpec {
			name: "Recruit".into(),
			card_type: CardType::Unit,
			might: 1,
			keywords: Vec::new(),
			triggers: Vec::new(),
		},
		count,
		here,
		there: false,
		choose: false,
		ready: None,
		per: None,
		ready_first: 0,
	};
	assert_eq!(
		parse_effect("Play two 1 Might Recruit unit tokens here."),
		Some(recruit(2, true))
	);
	assert_eq!(
		parse_effect("Play a 1 Might Recruit unit token into your base."),
		Some(recruit(1, false))
	);
	let Some(Effect::Token { token, ready, .. }) =
		parse_effect("Play a ready 3 Might Sprite unit token with [Temporary].")
	else {
		panic!("sprite");
	};
	assert_eq!(
		(token.keywords, ready),
		(vec!["temporary".to_string()], Some(true))
	);
	assert!(matches!(
		parse_effect("Play a Gold gear token exhausted."),
		Some(Effect::Token {
			ready: Some(false),
			..
		})
	));
	assert_eq!(
		parse_effect("Discard 1, then draw 2."),
		Some(Effect::Then {
			steps: vec![Effect::Discard { count: 1 }, Effect::Draw { count: 2 }]
		})
	);
	assert_eq!(
		parse_effect("Return a unit at a battlefield to its owner's hand."),
		Some(Effect::bounce(TargetKind::ANY_UNIT_AT_BATTLEFIELD))
	);
	assert_eq!(
		parse_effect("Move a unit from a battlefield to its base."),
		Some(Effect::Move {
			target: TargetKind::ANY_UNIT_AT_BATTLEFIELD,
			to: MoveTo::Base,
		})
	);
	assert_eq!(
		parse_effect("Give an enemy unit here -2 Might this turn."),
		Some(Effect::Might {
			amount: -2,
			target: TargetKind::ENEMY_UNIT_HERE,
			minimum: 0
		})
	);
}

/// Fixes from the code review: case-safe slicing, tag conditions with a minimum, unit
/// pairs, legend-only openings behind "Once each turn".
/// "When I become exhausted, choose one — • … • …", "When you hide a card here, …".
#[test]
fn exhausted_hide_and_modes() {
	let triggers = parse_trigger(
			"When I become exhausted, choose one — • Play a Gold gear token exhausted. • Pay [Chaos] to draw 1.",
		)
		.unwrap();
	assert_eq!(triggers[0].when, When::EXHAUSTED);
	let Effect::Choose { one, .. } = &triggers[0].effect else {
		panic!("modes: {:?}", triggers[0].effect);
	};
	assert!(matches!(one[0], Effect::Token { .. }));
	assert!(matches!(
		&one[1],
		Effect::Pay { power, effect, .. }
			if power == &[Power::Domain(Domain::Chaos)]
				&& **effect == Effect::Draw { count: 1 }
	));
	let triggers =
		parse_trigger("When you hide a card here, play a Gold gear token exhausted.").unwrap();
	assert_eq!(triggers[0].when, When::HIDE_HERE);
	// A mode with a target, or "one that hasn't been chosen this turn": not read yet.
	assert!(
		parse_trigger("When I become exhausted, choose one — • Draw 1. • Deal 2 to a unit.")
			.is_none()
	);
	assert!(
		parse_trigger(
			"When I become exhausted, choose one that hasn't been chosen this turn — • Draw 1. • Gain 1 XP."
		)
		.is_none()
	);
}

#[test]
fn reads_do_times() {
	assert_eq!(
		parse_effect("Do  this 2 times: Deal 3 to a unit. (You can choose different units)."),
		Some(Effect::Times {
			count: Amount::Fixed(2),
			effect: Box::new(Effect::Deal {
				amount: Amount::Fixed(3),
				target: TargetKind::ANY_UNIT,
			})
		})
	);
	// Six targets, chosen one at a time.
	assert_eq!(
		parse_effect("Do this 6 times: Deal 2 to a unit. (You can choose different units)."),
		Some(Effect::Times {
			count: Amount::Fixed(6),
			effect: Box::new(Effect::Deal {
				amount: Amount::Fixed(2),
				target: TargetKind::ANY_UNIT,
			})
		})
	);
}

#[test]
fn reads_effects_at_a_battlefield() {
	assert!(matches!(
		parse_effect("Deal 3 to all enemy units at a battlefield."),
		Some(Effect::AtBattlefield { .. })
	));
}

#[test]
fn reads_choose_if_might() {
	assert_eq!(
		parse_effect(
			"Choose a unit at a battlefield. If it has 3 Might or less, banish it. Otherwise, return it to its owner's hand."
		),
		Some(Effect::If {
			condition: Check::Might {
				who: Subject::It,
				bounds: Bounds::at_most(3),
			}
			.into(),
			effect: Box::new(Effect::Put {
				target: TargetKind::ANY_UNIT_AT_BATTLEFIELD,
				to: PutTo::Banishment,
			}),
			otherwise: Some(Box::new(Effect::bounce(
				TargetKind::ANY_UNIT_AT_BATTLEFIELD
			))),
		})
	);
}

#[test]
fn reads_then_if() {
	assert_eq!(
		parse_effect("Draw 1. Then, if it's not your turn, discard 1."),
		parse_effect("Draw 1. If it's not your turn, discard 1.")
	);
	assert!(parse_effect("Draw 1. Then, if it's not your turn, discard 1.").is_some());
}

#[test]
fn reads_choose_or_ready_me() {
	let triggers =
		parse_trigger("When you choose or ready me, give me +1 Might this turn.").unwrap();
	let whens: Vec<When> = triggers.iter().map(|trigger| trigger.when).collect();
	assert_eq!(whens, [When::CHOSEN, When::READIED]);
}

#[test]
fn reads_up_to_n() {
	for (text, count) in [
		("Buff up to four friendly units.", 4),
		("Buff up to two other friendly units.", 2),
		("Move up to 2 friendly units to base.", 2),
		("Deal 1 to each of up to 2 units.", 2),
	] {
		let effect = parse_effect(text);
		eprintln!("{text} -> {effect:?}");
		let Some(Effect::UpTo {
			count: read,
			effect,
			..
		}) = effect
		else {
			panic!("{text}: not read as up_to");
		};
		assert_eq!(read, count, "{text}");
		assert_eq!(effect.slots().len(), 1, "{text}");
	}
}
