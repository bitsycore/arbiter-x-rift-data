//! Tests of a legend's cards, or a few named cards, read together.

use crate::*;

#[test]
fn reads_zed() {
	let token = parse_effect(
		"Play a 0 Might Shadow Clone unit token. (It has \"When I attack, you may banish a unit from your trash. If you do, give me [Assault 4] this turn.\")",
	);
	let Some(Effect::Token { token, .. }) = token else {
		panic!("{token:?}");
	};
	assert_eq!(token.triggers.len(), 1);
	assert_eq!(
		parse_count("card with my name in your trash"),
		Some(Count::NamedInTrash)
	);
	let ability = parse_activated("Disempower me, Exhaust: Discard 1, then draw 1.").unwrap();
	assert!(ability.disempower && ability.exhaust);
	assert!(parse_trigger("When you banish a card you own, empower me.").is_some());
	assert!(
		parse_trigger(
			"When I become [Empowered], banish an enemy unit at a battlefield with 3 Might or less."
		)
		.is_some()
	);
	assert!(
		manual_line("When you play me, deal damage to a unit equal to the damage marked on it.")
			.is_some()
	);
}

#[test]
fn reads_evelynn() {
	assert!(matches!(
		manual_line("You may hide an additional card here."),
		Some(Manual::Keyword(keyword)) if keyword == "extra-hide"
	));
	assert!(matches!(
		manual_line(
			"Choose a friendly unit, then choose one — • Move it to an open battlefield. • Give it [Ganking] this turn if there are no open battlefields."
		),
		Some(Manual::Effect(Effect::Choose { one, .. })) if one.len() == 2
	));
	assert!(matches!(
		manual_line("Move an enemy unit that moved this turn."),
		Some(Manual::Effect(Effect::Where { filter, .. })) if filter.moved
	));
	let Some(Manual::Trigger(trigger)) = manual_line(
		"For each player, the first time they play a unit or gear here each turn, they [Predict].",
	) else {
		panic!("Rakelstake");
	};
	assert!(trigger.once_per_turn);
	assert!(matches!(
		manual_line(
			"Play a Gold gear token exhausted. If it's your turn and you played this from face down, play three ready Gold gear tokens instead."
		),
		Some(Manual::Effect(Effect::If { .. }))
	));
}

#[test]
fn reads_seraphine() {
	assert!(matches!(
		manual_line(
			"Choose two — • Deal 2 to a unit. • Play two 1 Might Recruit unit tokens. • Give up to two units each +1 Might this turn. • Look at the top 2 cards of your Main Deck, draw 1 and recycle the other."
		),
		Some(Manual::Effect(Effect::Choose { count: 2, one, .. })) if one.len() == 4
	));
	assert!(matches!(
		manual_line(
			"As an additional cost to play a spell, you may exhaust me and three friendly units to reduce the cost of that spell by {2}."
		),
		Some(Manual::SpellExhaust(SpellExhaust {
			units: 3,
			reduce: 2
		}))
	));
	let Some(Manual::Trigger(trigger)) = manual_line(
		"Once each turn, when you exhaust three or more friendly units at the same time, you may draw 1.",
	) else {
		panic!("Seraphine, Inspiring");
	};
	assert_eq!(trigger.when.together, 3);
	assert!(matches!(
		manual_line(
			"When you play a card with Energy cost {7} or more, you may play me from your trash for [Order]."
		),
		Some(Manual::TrashTrigger(_))
	));
	assert!(matches!(
		manual_line(
			"If you would play a unit token to a location while I'm at a battlefield, you may play a 3 Might Mech unit token to that same location instead."
		),
		Some(Manual::TokenInstead(TokenSpec { might: 3, .. }))
	));
}

#[test]
fn reads_shen() {
	assert_eq!(
		parse_effect("Choose a unit. Its base Might becomes 5 this turn."),
		Some(Effect::BaseMight {
			amount: Amount::Fixed(5),
			target: TargetKind::ANY_UNIT
		})
	);
	assert_eq!(
		parse_effect(
			"Choose a unit. Prevent the next 7 damage that would be dealt to it this turn. (Opponents can assign it extra combat damage to kill it.)"
		),
		Some(Effect::Prevent {
			amount: 7,
			target: TargetKind::ANY_UNIT
		})
	);
	let aura = parse_aura(
			"I have [Shield 3] while I'm at a battlefield with exactly one other unit you control. (+3 Might while I'm a defender.)",
		)
		.unwrap();
	assert_eq!(aura.conditions, [Check::Paired { who: Subject::Me }.into()]);
	assert!(
		manual_line(
			"Choose a unit. If it's [Empowered], disempower it. Then kill it if it has 3 Might or less."
		)
		.is_some()
	);
}

#[test]
fn reads_vex() {
	let triggers = parse_trigger(
		"When you [Stun] an enemy unit at a battlefield, you may move me to that battlefield.",
	)
	.unwrap();
	assert_eq!(triggers[0].when.on, On::YouStun);
	assert!(triggers[0].optional);
	assert!(matches!(
		triggers[0].effect,
		Effect::Move {
			to: MoveTo::There,
			..
		}
	));
	let triggers = parse_trigger(
			"When you move an enemy unit, you may exhaust this to [Stun] it. (It doesn't deal combat damage this turn.)",
		)
		.unwrap();
	assert_eq!(triggers[0].when.on, On::YouMove);
	let triggers = parse_trigger(
			"When I hold, at the start of your next Main Phase, you may move an enemy unit to this battlefield.",
		)
		.unwrap();
	assert!(matches!(
		triggers[0].effect,
		Effect::Later {
			at: Moment::MainPhase,
			..
		}
	));
	let triggers = parse_trigger(
		"When I hold, the next time you play a unit this turn, ready it and [Buff] it.",
	)
	.unwrap();
	assert!(matches!(
		triggers[0].effect,
		Effect::Later {
			at: Moment::YouPlay,
			..
		}
	));
	let triggers = parse_trigger(
			"When a unit here is returned to a player's hand, that player may pay {1} to channel 1 rune exhausted.",
		)
		.unwrap();
	assert_eq!(triggers[0].when, When::RETURNED_HERE);
	let dread = parse_effect(
		"[Stun] an attacking enemy unit. If it's already stunned, return it to its owner's hand instead.",
	)
	.unwrap();
	assert!(matches!(dread, Effect::If { .. }));
	let ability =
		parse_activated("[Action][>] {1}[Rainbow], Exhaust: [Stun] an enemy unit attacking here.")
			.unwrap();
	assert!(ability.exhaust && ability.action);
	let aura = parse_aura("Units here have \"Exhaust: Gain 1 XP.\"").unwrap();
	assert_eq!(aura.grant.activated.len(), 1);
}

#[test]
fn reads_vi() {
	let triggers = parse_trigger(
		"When you conquer, if you assigned 3 or more excess damage, you may exhaust me to ready a unit.",
	)
	.unwrap();
	assert!(triggers[0].optional);
	assert!(triggers[0].condition.is_some());
	let triggers = parse_trigger(
			"When I conquer, if you assigned 3 or more excess damage, play two Gold gear tokens exhausted. (They have \"[Reaction][>] Kill this, Exhaust: [Add] [Rainbow].\")",
		)
		.unwrap();
	assert!(triggers[0].condition.is_some());
	let triggers = parse_trigger(
			"The first time a player plays a non-token unit here each turn, they may move another unit they control here to its base.",
		)
		.unwrap();
	assert_eq!(triggers[0].when.on, On::PlayedHere);
	assert!(triggers[0].when.filter.non_token);
	assert!(triggers[0].once_per_turn && triggers[0].optional);
	let triggers =
		parse_trigger("When a player plays a unit here, they may pay {1} to [Buff] it.").unwrap();
	assert_eq!(triggers[0].when, When::PLAYED_HERE);
	assert!(triggers[0].optional);
	let aura = parse_aura("I have +2 Might while I'm attacking with another unit.").unwrap();
	assert_eq!(aura.conditions.len(), 3);
}

#[test]
fn reads_rumble() {
	let triggers = parse_trigger(
			"When I conquer, you may recycle another friendly unit to play a Mech from your trash. Reduce its Energy cost by the Might of the unit you recycled.",
		)
		.unwrap();
	assert!(triggers[0].optional);
	assert_eq!(triggers[0].effect.slots().len(), 2);
	assert!(
		triggers[0].effect.slots()[1]
			.filter
			.is_some_and(|filter| filter.tag.is_some_and(|tag| tag.as_str() == "Mech"))
	);
	let triggers = parse_trigger("When you play me, ready another friendly Mech.").unwrap();
	assert!(matches!(triggers[0].effect, Effect::Where { filter, .. } if filter.tag.is_some()));
	let danger = parse_effect("Give your Mechs +1 Might this turn.").unwrap();
	assert!(matches!(&danger, Effect::Each { group, .. } if group.tags == ["Mech"]));
	assert_eq!(
		parse_effect("Put the top 2 cards of your Main Deck into your trash."),
		Some(Effect::Burn {
			unit: None,
			count: 2
		})
	);
	let reveal = parse_effect(
			"Reveal the top card of your Main Deck. If it's a spell, put it in your hand. Otherwise, recycle it.",
		)
		.unwrap();
	assert!(matches!(
		reveal,
		Effect::Dig {
			count: 1,
			may: false,
			reveal: true,
			..
		}
	));
	let rig = parse_activated(
			"{1}[Fury], Recycle a unit from your trash, Exhaust: Play a 3 Might Mech unit token to your base.",
		)
		.unwrap();
	assert_eq!(rig.recycle, 1);
	assert_eq!(rig.recycle_what, Some(Chooses::Unit));
	assert!(rig.exhaust);
}

#[test]
fn reads_fiora() {
	let triggers = parse_trigger(
			"When one of your units becomes [Mighty], you may exhaust me to channel 1 rune exhausted. (A unit is Mighty while it has 5+ Might.)",
		)
		.unwrap();
	assert_eq!(triggers[0].when, When::FRIENDLY_UNIT_BECOMES_MIGHTY);
	let triggers =
		parse_trigger("When a unit you control becomes [Mighty], you may pay [Order] to ready it.")
			.unwrap();
	assert_eq!(triggers[0].when, When::FRIENDLY_UNIT_BECOMES_MIGHTY);
	let triggers =
		parse_trigger("When I attack or defend one on one, double my Might this combat.").unwrap();
	assert_eq!(triggers.len(), 2);
	assert!(matches!(triggers[0].effect, Effect::ThisCombat { .. }));
	assert!(triggers[0].condition.is_some());
	let triggers = parse_trigger(
		"When I conquer a battlefield that was uncontrolled, deal damage equal to my Might to an enemy unit in a base.",
	)
	.unwrap();
	assert_eq!(triggers[0].when, When::CONQUER_OPEN);
	let riposte = parse_effect(
			"Choose a friendly unit and a spell. Counter that spell and give that unit +Might equal to that spell's Energy cost this turn.",
		)
		.unwrap();
	assert_eq!(riposte.slots().len(), 2);
	let strike = parse_effect(
			"Choose an equipped friendly unit. It deals damage equal to its Might to an enemy unit. Then detach an Equipment from it.",
		)
		.unwrap();
	assert_eq!(strike.slots().len(), 2);
	assert!(
		strike.slots()[0]
			.filter
			.is_some_and(|filter| filter.equipped)
	);
	assert!(strike.slots()[1].filter.is_none());
	let triggers = parse_trigger(
		"When you conquer here, you may ready a friendly gear. If it's an Equipment, you may detach it.",
	)
	.unwrap();
	assert!(triggers[0].optional);
}

#[test]
fn reads_altar_of_blood() {
	let library = import_sets([r#"
- id: unl-206
  name: Altar of Blood
  type: Battlefield
  text: "If a unit here would die during combat, its controller may pay :rb_rune_rainbow::rb_rune_rainbow::rb_rune_rainbow: to heal it, exhaust it, and recall it instead."
"#])
		.unwrap();
	let altar = library.pool.get(&CardId::new("rb:unl-206")).unwrap();
	assert!(!altar.partial);
	let replacement = &altar.replacements[0];
	assert!(replacement.its_controller && replacement.filter.in_combat);
	assert!(replacement.optional());
}

#[test]
fn reads_ezreal_and_orianna() {
	let library = import_sets([r#"
- id: sfd-199
  name: "Ezreal, Prodigal Explorer"
  type: Legend
  domains: [Mind, Chaos]
  text: ":rb_exhaust:: [Reaction] — Draw 1. Use only if you've chosen enemy units and/or gear twice this turn with spells or unit abilities."
- id: rad-145
  name: "Orianna, Lady of Clockwork"
  type: Legend
  domains: [Calm, Mind]
  text: "At the start of your Main Phase, you may pay :rb_energy_1: to choose a friendly gear. It becomes a unit gear with Might equal to its Energy cost until you choose another gear with me."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	let ezreal = card("rb:sfd-199");
	assert!(!ezreal.partial);
	assert!(ezreal.activated[0].reaction && ezreal.activated[0].condition.is_some());
	let orianna = card("rb:rad-145");
	assert!(!orianna.partial);
	assert_eq!(orianna.triggers[0].when, When::START_OF_MAIN);
	assert!(orianna.triggers[0].optional);
}

#[test]
fn reads_the_list_and_runeblade_anvil() {
	let library = import_sets([r#"
- id: unl-138
  name: The List
  type: Gear
  domains: [Chaos]
  energy: 1
  text: "As you play this, name a tag. (For example, Miss Fortune, Demacia, and Poro are tags.)\nExhaust: Give a unit with the named tag -2 :rb_might: this turn."
- id: rad-012
  name: Runeblade Anvil
  type: Gear
  domains: [Fury]
  energy: 1
  text: "When you play this or when this leaves the board, banish the top card of your Main Deck. Until your next Ending Phase, you may play that card. (You still pay its costs.)\n:rb_energy_2::rb_rune_fury:, :rb_exhaust:: Kill this."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	let list = card("rb:unl-138");
	assert!(!list.partial && list.name_tag);
	assert!(matches!(
		list.activated[0].effect,
		Effect::Where { filter, .. } if filter.named_tag
	));
	let anvil = card("rb:rad-012");
	assert!(!anvil.partial);
	assert_eq!(anvil.triggers.len(), 2);
	assert_eq!(anvil.triggers[1].when, When::LEAVES_BOARD);
	assert!(matches!(
		anvil.triggers[0].effect,
		Effect::Dig {
			take: DigTake::Permit,
			..
		}
	));
}

#[test]
fn reads_jhin_virtuoso() {
	// "You may banish it", stored with the legend; four make the payoff.
	match manual_line(
		"When you play a spell, if you spent {4} or more, you may banish it. Then, if there are four spells banished with me, put each in its trash, channel 4 runes, and draw 1.",
	) {
		Some(Manual::Trigger(trigger)) => {
			assert!(trigger.optional);
			assert!(matches!(trigger.effect, Effect::BanishWithMe { at: 4, .. }));
		}
		_ => panic!("Jhin, Virtuoso not read"),
	}
}
