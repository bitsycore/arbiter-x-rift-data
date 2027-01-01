//! Tests of the batches of cards read together to complete deck lists.

use crate::*;
use arbiter_x_kernel_rift::cards::CostOf;

#[test]
fn reads_coverage_batch() {
	let library = import_sets([r#"
- id: ogn-277
  name: Back-Alley Bar
  type: Battlefield
  domains: [Colorless]
  text: "When a unit moves from here, give it +1 :rb_might: this turn."
- id: rad-083
  name: Stalwart Goatherd
  type: Unit
  domains: [Body]
  energy: 3
  might: 3
  text: "When you play me, you may kill a gear with Energy cost :rb_energy_4: or less."
- id: ven-080
  name: Noxian Demolitionist
  type: Unit
  domains: [Fury]
  energy: 4
  might: 4
  text: "When I conquer, you may kill a gear with Energy cost no more than my :rb_might:."
- id: ven-088
  name: Jayce, Hammer in Hand
  type: Unit
  domains: [Body]
  energy: 5
  might: 5
  text: "When I become ready, choose one to give me this turn —\n• [Assault 2] (+2 :rb_might: while I'm an attacker.)\n• [Deflect 2] (Opponents must pay :rb_rune_rainbow::rb_rune_rainbow: to choose me with a spell or ability.)\n• [Ganking] (I can move from battlefield to battlefield.)"
- id: ven-149
  name: Jayce, Defender of Tomorrow
  type: Legend
  domains: [Body, Mind]
  text: "[Empowered][>] :rb_energy_1:, :rb_exhaust:: Ready 2 gear."
- id: ven-139
  name: Akali, Rogue Assassin
  type: Legend
  domains: [Fury, Calm]
  text: "[Action][>] :rb_exhaust:: If it's your turn, move a friendly unit in a showdown to base and if I'm [Empowered], ready it."
- id: unl-184
  name: Thrill of the Hunt
  type: Spell
  domains: [Fury, Body]
  energy: 2
  text: "Banish a friendly unit, then its owner plays it to any battlefield, ignoring its cost."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	let bar = card("rb:ogn-277");
	assert!(!bar.partial);
	assert_eq!(bar.triggers[0].when, When::MOVES_FROM_HERE);
	let goatherd = card("rb:rad-083");
	assert!(!goatherd.partial);
	assert!(matches!(
		&goatherd.triggers[0].effect,
		Effect::Where { filter, .. } if filter.max_energy == Some(4)
	));
	let demolitionist = card("rb:ven-080");
	assert!(matches!(
		&demolitionist.triggers[0].effect,
		Effect::Where { filter, .. } if filter.max_energy_my_might
	));
	let hammer = card("rb:ven-088");
	assert!(!hammer.partial);
	assert_eq!(hammer.triggers[0].when, When::BECOMES_READY);
	for id in ["rb:ven-149", "rb:ven-139"] {
		let legend = card(id);
		assert!(!legend.partial, "{id}");
		assert_eq!(legend.activated.len(), 1, "{id}");
	}
	assert!(card("rb:ven-139").activated[0].action);
	assert!(matches!(
		card("rb:unl-184").effect,
		Some(Effect::Then { .. })
	));
}

#[test]
fn reads_hall_batch() {
	let library = import_sets([r#"
- id: ogn-123
  name: Unchecked Power
  type: Spell
  domains: [Mind]
  energy: 7
  text: "Exhaust all friendly units, then deal 12 to all units at battlefields."
- id: ogn-287
  name: Sigil of the Storm
  type: Battlefield
  domains: [Colorless]
  text: "When you conquer here, recycle one of your runes."
- id: rad-163
  name: Hunters' Circle
  type: Battlefield
  domains: [Colorless]
  text: "For each player, the first unit or gear they play here on their turn costs :rb_energy_1: less."
- id: sfd-209
  name: Forgotten Monument
  type: Battlefield
  domains: [Colorless]
  text: "Players can't score here until their third turn."
- id: sfd-216
  name: Rockfall Path
  type: Battlefield
  domains: [Colorless]
  text: "Units can't be played here."
- id: unl-205
  name: Abandoned Hall
  type: Battlefield
  domains: [Colorless]
  text: "When a player plays a spell, they may give a unit they control here +1 :rb_might: this turn."
- id: sfd-080
  name: Bellows Breath
  type: Spell
  domains: [Mind]
  energy: 1
  text: "Deal 1 to up to three units at the same location."
- id: ven-044
  name: Astral Heron
  type: Unit
  domains: [Calm]
  energy: 7
  might: 7
  text: "When you play your first card each turn, if I'm at a battlefield, your next card costs :rb_energy_2::rb_rune_rainbow::rb_rune_rainbow: less."
- id: ven-066
  name: Temporal Breach
  type: Spell
  domains: [Mind]
  energy: 2
  text: "Banish a unit, then its owner plays it to the same location, ignoring its cost."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:ogn-123",
		"rb:ogn-287",
		"rb:rad-163",
		"rb:sfd-209",
		"rb:sfd-216",
		"rb:unl-205",
		"rb:sfd-080",
		"rb:ven-044",
		"rb:ven-066",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert_eq!(
		card("rb:ogn-287").triggers[0].effect,
		Effect::RecycleRunes { one: true }
	);
	assert_eq!(card("rb:sfd-216").prohibitions[0].cant, Act::PlayUnits);
	assert!(matches!(
		card("rb:sfd-080").effect,
		Some(Effect::UpTo {
			count: 3,
			same_location: true,
			total_might: None,
			each_location: false,
			..
		})
	));
	assert!(matches!(
		card("rb:unl-205").triggers[0].when.on,
		On::PlayerPlays(_)
	));
}

#[test]
fn reads_lab_batch() {
	let library = import_sets([r#"
- id: unl-209
  name: Dusk Rose Lab
  type: Battlefield
  domains: [Colorless]
  text: "At the start of your Beginning Phase, you may kill a unit you control here to draw 1. (This happens before scoring.)"
- id: unl-212
  name: Frozen Fortress
  type: Battlefield
  domains: [Colorless]
  text: "At the start of each player's Beginning Phase, deal 1 to each unit here. (This happens before scoring.)"
- id: ogn-290
  name: The Arena's Greatest
  type: Battlefield
  domains: [Colorless]
  text: "At the start of each player's first Beginning Phase, that player gains 1 point."
- id: ogn-291
  name: The Candlelit Sanctum
  type: Battlefield
  domains: [Colorless]
  text: "When you conquer here, look at the top two cards of your Main Deck. You may recycle one or both of them. Put those you don't back in any order."
- id: unl-179
  name: Rift Herald
  type: Unit
  domains: [Order]
  energy: 8
  power: 1
  might: 7
  text: "[Deathknell][>] Play a unit from your hand to your base, ignoring its Energy cost. (When I die, get the effect. You must still pay its Power cost.)"
- id: sfd-196
  name: Defiant Dance
  type: Spell
  domains: [Calm, Chaos]
  energy: 1
  power: 1
  text: "[Reaction] (Play any time, even before spells and abilities resolve.)\nGive a unit +2 :rb_might: this turn and another unit -2 :rb_might: this turn."
- id: ven-140
  name: Shuriken Flip
  type: Spell
  domains: [Fury, Calm]
  energy: 1
  power: 1
  text: "Deal 2 to up to one enemy unit at a battlefield, then move a friendly unit."
- id: ogn-014
  name: Sky Splitter
  type: Spell
  domains: [Fury]
  energy: 8
  power: 1
  text: "[Action] (Play on your turn or in showdowns.)\nThis spell's Energy cost is reduced by the highest Might among units you control.\nDeal 5 to a unit at a battlefield."
- id: sfd-136
  name: Hard Bargain
  type: Spell
  domains: [Chaos]
  energy: 2
  text: "[Reaction] (Play any time, even before spells and abilities resolve.)\nCounter a spell unless its controller pays :rb_energy_2:."
- id: rad-042
  name: Orianna, Exquisite
  type: Unit
  domains: [Calm]
  energy: 3
  might: 4
  text: "[Shield] (+1 :rb_might: while I'm a defender.)\nI don't deal combat damage unless there's a friendly gear here."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:unl-209",
		"rb:unl-212",
		"rb:ogn-290",
		"rb:ogn-291",
		"rb:unl-179",
		"rb:sfd-196",
		"rb:ven-140",
		"rb:ogn-014",
		"rb:sfd-136",
		"rb:rad-042",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert_eq!(card("rb:unl-209").triggers[0].when, When::START_OF_TURN);
	assert_eq!(
		card("rb:unl-212").triggers[0].when,
		When::EACH_START_OF_TURN
	);
	assert_eq!(
		card("rb:ogn-014").discounts[0].per,
		Some(Count::HighestMight)
	);
	assert!(matches!(
		card("rb:sfd-136").effect,
		Some(Effect::Counter { unless_pays: 2, .. })
	));
	assert_eq!(card("rb:rad-042").auras.len(), 1);
}

#[test]
fn reads_fan_batch() {
	let library = import_sets([r#"
- id: sfd-128
  name: Overzealous Fan
  type: Unit
  domains: [Chaos]
  energy: 2
  might: 2
  tags: [Noxus]
  text: "When I defend, you may kill me to move an attacking unit to its base."
- id: ogn-034
  name: "Tryndamere, Barbarian"
  type: Unit
  supertype: Champion
  domains: [Fury]
  energy: 7
  power: 2
  might: 8
  tags: [Tryndamere, Freljord]
  text: "When I conquer after an attack, if you assigned 5 or more excess damage to enemy units, you score 1 point."
- id: sfd-195
  name: "Irelia, Blade Dancer"
  type: Legend
  domains: [Calm, Chaos]
  tags: [Irelia]
  text: "When you choose a friendly unit, you may exhaust me and pay :rb_rune_rainbow: to ready it.\nWhen you conquer, you may pay :rb_energy_1: to ready me."
- id: ven-145
  name: "Nasus, Curator of the Sands"
  type: Legend
  domains: [Calm, Mind]
  tags: [Nasus]
  text: "When you play a unit, gear, or activated ability with Energy cost :rb_energy_7: or more, you may exhaust me to ready up to 2 runes."
- id: ven-099
  name: Tornado Warrior
  type: Unit
  domains: [Chaos]
  energy: 3
  might: 3
  tags: [Yordle, Bandle City]
  text: "[Hidden] (Hide now for :rb_rune_rainbow: to react with later for :rb_energy_0:.)\nWhen you play me from face down, you may empower something here. Disempower it at end of turn."
- id: ven-021
  name: "Akali, Deadly Weapon"
  type: Unit
  supertype: Champion
  domains: [Fury]
  energy: 3
  might: 3
  tags: [Ionia, Akali]
  text: "[Empower] :rb_energy_2::rb_rune_fury: (:rb_energy_2::rb_rune_fury:: Empower me. Use only if not Empowered.)\nWhen I move, you may deal 1 to a unit at a battlefield I moved to or from. If I'm [Empowered], deal 2 instead.\n[Empowered][>] I have +1 :rb_might:."
- id: ogn-247
  name: "Kai'Sa, Daughter of the Void"
  type: Legend
  domains: [Fury, Mind]
  tags: [Kai'Sa]
  text: ":rb_exhaust:: [Reaction] — [Add] :rb_rune_rainbow:. Use only to play spells. (Abilities that add resources can't be reacted to.)"
- id: sfd-189
  name: "Ornn, Fire Below the Mountain"
  type: Legend
  domains: [Calm, Mind]
  tags: [Ornn]
  text: ":rb_exhaust:: [Reaction] — [Add] :rb_rune_rainbow:. Use only to play gear or use gear abilities. (Abilities that add resources can't be reacted to.)"
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:sfd-128",
		"rb:ogn-034",
		"rb:sfd-195",
		"rb:ven-145",
		"rb:ven-099",
		"rb:ven-021",
		"rb:ogn-247",
		"rb:sfd-189",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(format!("{:?}", card("rb:ogn-247")).contains("Spells"));
	assert!(format!("{:?}", card("rb:sfd-189")).contains("Gear"));
	assert!(format!("{:?}", card("rb:ven-021")).contains("Moved"));
	assert_eq!(card("rb:sfd-195").triggers.len(), 2);
}

#[test]
fn reads_baron_batch() {
	let library = import_sets([r#"
- id: unl-147
  name: Baron Nashor
  type: Unit
  domains: [Chaos]
  energy: 10
  power: 3
  might: 12
  tags: [The Void]
  text: "As you play me, add the Baron Pit battlefield token to the board if it's not there already. If you do, I enter there. (It has \"Units can move here from anywhere.\")\nI can't be chosen by enemy spells and abilities.\nOther friendly units have +2 :rb_might:."
- id: rad-149
  name: "Riven, The Exile"
  type: Legend
  domains: [Calm, Chaos]
  tags: [Riven]
  text: Units you play to battlefields you control enter ready.
- id: rad-137
  name: "Mordekaiser, Dominating"
  type: Unit
  supertype: Champion
  domains: [Order]
  energy: 9
  power: 2
  might: 8
  tags: [Noxus, Mordekaiser]
  text: "When you play me or when I attack, you may discard 1 to kill a unit or gear."
- id: ven-155
  name: "Kennen, Heart of the Tempest"
  type: Legend
  domains: [Order, Chaos]
  tags: [Yordle, Kennen]
  text: "When you play a card from anywhere other than your hand, empower me.\n[Action][>] Disempower me, :rb_exhaust:: Give a unit [Assault 2] this turn. (+2 :rb_might: while it's an attacker.)"
- id: ogn-022
  name: Thermo Beam
  type: Spell
  domains: [Fury]
  energy: 5
  power: 2
  text: "[Action] (Play on your turn or in showdowns.)\nKill all gear."
- id: unl-t01
  name: Baron Pit
  type: Battlefield
  supertype: Token
  domains: [Colorless]
  text: "(You can't start the game with a token battlefield.)\nUnits can move here from anywhere."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:unl-147",
		"rb:unl-t01",
		"rb:rad-149",
		"rb:rad-137",
		"rb:ven-155",
		"rb:ogn-022",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert_eq!(
		card("rb:unl-147").adds_battlefield,
		Some(CardId::new("rb:unl-t01"))
	);
	assert!(card("rb:unl-t01").token);
	assert!(card("rb:unl-t01").has_keyword(Keyword::MoveHereFromAnywhere));
	assert!(card("rb:rad-149").has_keyword(Keyword::ReadyAtHeldBattlefields));
	assert_eq!(card("rb:rad-137").triggers.len(), 2);
	assert!(matches!(
		card("rb:ogn-022").effect,
		Some(Effect::Each { .. })
	));
}

#[test]
fn reads_alpha_batch() {
	let library = import_sets([r#"
- id: ogn-018
  name: Noxus Saboteur
  type: Unit
  domains: [Fury]
  energy: 3
  might: 3
  tags: [Trifarian, Noxus]
  text: "Your opponents' [Hidden] cards can't be revealed here."
- id: rad-114
  name: "Riven, Deserter"
  type: Unit
  supertype: Champion
  domains: [Chaos]
  energy: 5
  power: 1
  might: 5
  tags: [Riven]
  text: "When another friendly unit becomes exhausted, give me +1 :rb_might: this turn.\nExhaust a friendly unit: Ready a unit. Use this ability only once each turn."
- id: rad-150
  name: Blade of the Exile
  type: Gear
  supertype: Signature
  domains: [Calm, Chaos]
  energy: 3
  power: 1
  tags: [Equipment, Riven]
  text: "[Equip] — :rb_rune_rainbow: or exhaust a friendly unit. (Pay the cost: Attach this to a unit you control.)"
  equipment:
    might: 3
    text: "[Ganking] (I can move from battlefield to battlefield.)"
- id: sfd-150
  name: Last Rites
  type: Gear
  domains: [Chaos]
  energy: 3
  tags: [Equipment]
  text: "[Equip] — :rb_rune_chaos:, Recycle 2 cards from your trash (Pay the cost: Attach this to a unit you control.)"
  equipment:
    might: 2
    text: "When I conquer or hold, you may play a unit from your trash. (You still pay its costs.)"
- id: ogn-221
  name: Imperial Decree
  type: Spell
  domains: [Order]
  energy: 5
  power: 2
  text: "[Action] (Play on your turn or in showdowns.)\nWhen any unit takes damage this turn, kill it."
- id: unl-074
  name: Frigid Jewel
  type: Gear
  domains: [Mind]
  energy: 2
  text: "When you draw your second card each turn, give a friendly unit +2 :rb_might: this turn."
- id: unl-192
  name: Alpha Strike
  type: Spell
  supertype: Signature
  domains: [Calm, Body]
  energy: 3
  power: 1
  tags: [Master Yi]
  text: "[Action] (Play on your turn or in showdowns.)\nChoose a friendly unit. It deals damage equal to its Might split among enemy units at battlefields. Then for each unit this kills, do this: Gain 1 XP."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:ogn-018",
		"rb:rad-114",
		"rb:rad-150",
		"rb:sfd-150",
		"rb:ogn-221",
		"rb:unl-074",
		"rb:unl-192",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert_eq!(card("rb:ogn-018").prohibitions[0].cant, Act::RevealHidden);
	assert_eq!(card("rb:rad-114").activated[0].exhaust_units, 1);
	assert_eq!(card("rb:rad-150").activated.len(), 2);
	assert_eq!(card("rb:sfd-150").activated[0].recycle, 2);
	assert_eq!(card("rb:unl-074").triggers[0].when, When::SECOND_DRAW);
	assert!(matches!(
		card("rb:unl-192").effect,
		Some(Effect::Split { .. })
	));
}

#[test]
fn reads_forge_batch() {
	let library = import_sets([r#"
- id: sfd-208
  name: Forge of the Fluft
  type: Battlefield
  domains: [Colorless]
  text: "While you control this battlefield, friendly legends have \":rb_exhaust:: Attach an Equipment you control to a unit you control.\""
- id: ven-113
  name: "Kennen, Storm of Shuriken"
  type: Unit
  supertype: Champion
  domains: [Chaos]
  energy: 3
  power: 1
  might: 4
  tags: [Yordle, Kennen]
  text: "When you play me, [Burn 2]. (Put the top 2 cards of your Main Deck into your trash.)\nWhen I conquer, give a spell in your trash [Flow] equal to its cost this turn. (You may play it from your trash for its Flow cost. Then banish it.)"
- id: ven-104
  name: Tail-Cloaked Matriarch
  type: Unit
  domains: [Chaos]
  energy: 4
  might: 4
  tags: [Ionia]
  text: "[Empower] :rb_energy_2::rb_rune_chaos: (:rb_energy_2::rb_rune_chaos:: Empower me. Use only if not Empowered.)\nWhen I become [Empowered], you may choose a unit in your trash with Energy cost no more than :rb_energy_3: and Power cost no more than :rb_rune_rainbow:. Play it to your base, ignoring its cost."
- id: sfd-029
  name: "Rek'Sai, Breacher"
  type: Unit
  supertype: Champion
  domains: [Fury]
  energy: 3
  might: 3
  tags: [Rek'Sai, The Void]
  text: "[Accelerate] (You may pay :rb_energy_1::rb_rune_fury: as an additional cost to have me enter ready.)\n[Assault] (+1 :rb_might: while I'm an attacker.)\nFriendly units played from anywhere other than a player's hand have [Accelerate]."
- id: sfd-025
  name: "Rengar, Pouncing"
  type: Unit
  supertype: Champion
  domains: [Fury]
  energy: 3
  power: 1
  might: 3
  tags: [Cat, Rengar, Ixtal]
  text: "[Reaction] (Play any time, even before spells and abilities resolve, including to a battlefield you control.)\n[Assault 2] (+2 :rb_might: while I'm an attacker.)\nI can be played to a battlefield you're attacking."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:sfd-208",
		"rb:ven-113",
		"rb:ven-104",
		"rb:sfd-029",
		"rb:sfd-025",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(card("rb:sfd-208").has_keyword(Keyword::LegendsAttach));
	assert!(matches!(
		card("rb:ven-113").triggers[1].effect,
		Effect::GiveKeywords { .. }
	));
	assert_eq!(card("rb:ven-104").triggers[0].when, When::BECOMES_EMPOWERED);
	assert!(card("rb:sfd-029").has_keyword(Keyword::AccelerateNotFromHand));
	assert!(card("rb:sfd-025").has_keyword(Keyword::PlayToAttacked));
}

#[test]
fn reads_trove_batch() {
	let library = import_sets([r#"
- id: ogn-181
  name: Pack of Wonders
  type: Gear
  domains: [Chaos]
  energy: 2
  text: ":rb_exhaust:: Return another friendly gear, unit, or [Hidden] card to its owner's hand."
- id: ogn-186
  name: Treasure Trove
  type: Gear
  domains: [Chaos]
  energy: 2
  text: "When this leaves the board, draw 1 and channel 1 rune exhausted.\n:rb_rune_chaos:, :rb_exhaust:: Kill this."
- id: unl-189
  name: "Lillia, Bashful Bloom"
  type: Legend
  domains: [Calm, Mind]
  tags: [Lillia]
  text: ":rb_energy_4:, :rb_exhaust:: Play a ready 3 :rb_might: Sprite unit token with [Temporary]. This ability costs :rb_energy_1: less for each friendly unit with [Temporary]."
- id: unl-082
  name: "Lillia, Fae Fawn"
  type: Unit
  supertype: Champion
  domains: [Mind]
  energy: 3
  might: 3
  tags: [Fae, Lillia, Ionia]
  text: "[Accelerate] (You may pay :rb_energy_1::rb_rune_mind: as an additional cost to have me enter ready.)\nWhen I move from a location, play a 3 :rb_might: Sprite unit token with [Temporary] there. (Kill it at the start of its controller's Beginning Phase, before scoring.)"
- id: unl-083
  name: Smoke and Mirrors
  type: Spell
  domains: [Mind]
  energy: 2
  text: "[Hidden] (Hide now for :rb_rune_rainbow: to react with later for :rb_energy_0:.)\n[Action] (Play on your turn or in showdowns.)\nChoose a unit you control and another unit you control at a different location. If at least one of them has [Temporary], move each to the other's location. Draw 1."
- id: ven-045
  name: Helm of Suppression
  type: Gear
  domains: [Calm]
  energy: 4
  power: 1
  text: "[Empower] :rb_energy_4::rb_rune_calm: (:rb_energy_4::rb_rune_calm:: Empower this. Use only if not Empowered.)\nOpponents' spells cost :rb_energy_1: more. If this is [Empowered], they cost :rb_energy_1::rb_rune_rainbow: more instead."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:ogn-181",
		"rb:ogn-186",
		"rb:unl-189",
		"rb:unl-082",
		"rb:unl-083",
		"rb:ven-045",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(matches!(
		card("rb:ogn-181").activated[0].effect,
		Effect::Put { .. }
	));
	assert_eq!(card("rb:ogn-186").triggers[0].when, When::LEAVES_BOARD);
	assert!(card("rb:unl-189").activated[0].reduce_per.is_some());
	assert!(matches!(
		card("rb:unl-082").triggers[0].effect,
		Effect::Token { there: true, .. }
	));
	assert!(matches!(
		card("rb:unl-083").effect,
		Some(Effect::Then { .. })
	));
	assert_eq!(card("rb:ven-045").cost_changes.len(), 1);
	assert_eq!(
		card("rb:ven-045")
			.empowered
			.as_ref()
			.map(|grant| grant.cost_changes.len()),
		Some(1)
	);
}

#[test]
fn reads_ziggs_batch() {
	let library = import_sets([r#"
- id: sfd-043
  name: Emperor's Divide
  type: Spell
  domains: [Calm]
  energy: 2
  text: "[Hidden] (Hide now for :rb_rune_rainbow: to react with later for :rb_energy_0:.)\n[Action] (Play on your turn or in showdowns.)\nMove any number of friendly units at a battlefield to their base."
- id: unl-045
  name: Forgotten Signpost
  type: Gear
  domains: [Calm]
  energy: 2
  text: "[Action][>] Exhaust a unit you control, :rb_exhaust:: Move a different unit you control to the location of the unit you exhausted to pay for this ability."
- id: rad-112
  name: "Ziggs, Explosive"
  type: Unit
  supertype: Champion
  domains: [Chaos]
  energy: 4
  might: 4
  tags: [Bandle City, Ziggs]
  text: ":rb_energy_1:, :rb_exhaust:: Play a Bomb gear token to a battlefield. (It has [Deploy]. When it dies, deal 2 to an enemy there and kill your other Bombs there.)\nWhen I defend, you may kill a friendly gear to give me +2 :rb_might: this turn."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in ["rb:sfd-043", "rb:unl-045", "rb:rad-112"] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(matches!(
		card("rb:sfd-043").effect,
		Some(Effect::UpTo {
			count: Effect::ANY_NUMBER,
			..
		})
	));
	assert!(matches!(
		card("rb:unl-045").activated[0].effect,
		Effect::Move {
			to: MoveTo::Paid,
			..
		}
	));
	assert!(card("rb:rad-112").activated[0].effect.chooses_battlefield());
	assert_eq!(card("rb:rad-112").triggers[0].when, When::DEFEND);
}

#[test]
fn reads_diana_batch() {
	let library = import_sets([r#"
- id: rad-035
  name: Invigorating Bloom
  type: Gear
  domains: [Calm]
  energy: 3
  text: "When you play this, give a friendly unit +3 :rb_might: this turn.\nExhaust a friendly [Mighty] unit, :rb_exhaust:: Draw 1. (A unit is Mighty while it has 5+ :rb_might:.)"
- id: sfd-053
  name: "Janna, Savior"
  type: Unit
  supertype: Champion
  domains: [Calm]
  energy: 3
  power: 1
  might: 3
  tags: [Janna, Zaun]
  text: "[Reaction] (Play any time, even before spells and abilities resolve, including to a battlefield you control.)\nWhen you play me, heal your units here, then move an enemy unit from here to its base."
- id: unl-190
  name: Lilting Lullaby
  type: Spell
  supertype: Signature
  domains: [Calm, Mind]
  energy: 2
  power: 2
  tags: [Lillia]
  text: "[Reaction] (Play any time, even before spells and abilities resolve.)\nCounter a spell. Its controller can't play spells this turn."
- id: unl-079
  name: "Diana, Lunari"
  type: Unit
  supertype: Champion
  domains: [Mind]
  energy: 3
  might: 3
  tags: [Diana, Mount Targon]
  text: "When a showdown begins here, you may pay :rb_energy_1:. If you do, [Predict], then reveal the top card of your Main Deck. If it's a spell, draw it. (To Predict, look at the top card of your Main Deck. You may recycle it.)"
- id: unl-197
  name: "Diana, Scorn of the Moon"
  type: Legend
  domains: [Mind, Chaos]
  tags: [Diana]
  text: "[Reaction][>] :rb_exhaust:: [Add] :rb_energy_1:. Spend this Energy only during showdowns. (Abilities that add resources can't be reacted to.)"
- id: unl-198
  name: Moonfall
  type: Spell
  supertype: Signature
  domains: [Mind, Chaos]
  energy: 3
  power: 1
  tags: [Diana]
  text: "[Action] (Play on your turn or in showdowns.)\nChoose a battlefield where you have units. You may move up to one enemy unit to that battlefield. Then give enemy units there -2 :rb_might: this turn."
- id: unl-080
  name: "Hwei, Brooding Painter"
  type: Unit
  supertype: Champion
  domains: [Mind]
  energy: 5
  power: 1
  might: 5
  tags: [Ionia, Hwei]
  text: "When I move, draw 1, then discard 1. Then, do the following based on the discarded card's type:\n• Spell — Draw 1.\n• Gear — Ready up to 2 runes.\n• Unit — Give me +3 :rb_might: this turn."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:rad-035",
		"rb:sfd-053",
		"rb:unl-190",
		"rb:unl-079",
		"rb:unl-197",
		"rb:unl-198",
		"rb:unl-080",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(card("rb:rad-035").activated[0].exhaust_what.is_some());
	assert_eq!(card("rb:sfd-053").triggers[0].when, When::PLAYED);
	assert!(matches!(
		card("rb:unl-190").effect,
		Some(Effect::Then { .. })
	));
	assert_eq!(card("rb:unl-079").triggers[0].when, When::SHOWDOWN_START);
	assert!(matches!(
		card("rb:unl-197").activated[0].effect,
		Effect::Add {
			only: Some(AddOnly::Showdowns),
			..
		}
	));
	assert!(card("rb:unl-198").effect.as_ref().is_some_and(|effect| {
		effect.parts().iter().any(|part| {
			matches!(
				part,
				Effect::AtBattlefield {
					with_your_units: true,
					apart: false,
					..
				}
			)
		})
	}));
	assert_eq!(card("rb:unl-080").triggers[0].when, When::MOVE);
}

#[test]
fn reads_azir_batch() {
	let library = import_sets([r#"
- id: ogn-240
  name: "Sett, Kingpin"
  type: Unit
  supertype: Champion
  domains: [Order]
  energy: 4
  power: 1
  might: 5
  tags: [Sett, Ionia]
  text: "[Tank] (I must be assigned combat damage first.)\nI get +1 :rb_might: for each buffed friendly unit at my battlefield."
- id: ogn-270
  name: Showstopper
  type: Spell
  supertype: Signature
  domains: [Body, Order]
  energy: 1
  power: 1
  tags: [Sett]
  text: "Buff a friendly unit in your base, then move it to a battlefield. (If it doesn't have a buff, it gets a +1 :rb_might: buff.)"
- id: rad-144
  name: Realm of Death
  type: Spell
  supertype: Signature
  domains: [Fury, Order]
  energy: 2
  power: 1
  tags: [Mordekaiser]
  text: "Give an enemy unit -2 :rb_might: this turn and a friendly unit +2 :rb_might: this turn. They deal damage equal to their Mights to each other."
- id: sfd-154
  name: Guards!
  type: Spell
  domains: [Order]
  energy: 3
  text: "[Hidden] (Hide now for :rb_rune_rainbow: to react with later for :rb_energy_0:.)\nPlay a 2 :rb_might: Sand Soldier unit token. You may pay :rb_rune_order: to ready it."
- id: sfd-177
  name: "Azir, Sovereign"
  type: Unit
  supertype: Champion
  domains: [Order]
  energy: 4
  might: 4
  tags: [Bird, Azir, Shurima]
  text: "[Accelerate] (You may pay :rb_energy_1::rb_rune_order: as an additional cost to have me enter ready.)\nWhen I attack, you may move any number of your token units to this battlefield."
- id: sfd-197
  name: "Azir, Emperor of the Sands"
  type: Legend
  domains: [Calm, Order]
  tags: [Azir]
  text: "Your Sand Soldiers have [Weaponmaster].\n:rb_energy_1:, :rb_exhaust:: Play a 2 :rb_might: Sand Soldier unit token to your base. Use only if you've played an Equipment this turn."
- id: sfd-198
  name: Arise!
  type: Spell
  supertype: Signature
  domains: [Calm, Order]
  energy: 6
  power: 1
  tags: [Azir]
  text: "Play a 2 :rb_might: Sand Soldier unit token for each Equipment you control. Then ready two of them."
- id: sfd-210
  name: Hall of Legends
  type: Battlefield
  domains: [Colorless]
  text: "When you conquer here, you may pay :rb_energy_1: to ready your legend."
- id: unl-169
  name: "Ashe, Focused"
  type: Unit
  supertype: Champion
  domains: [Order]
  energy: 5
  power: 1
  might: 4
  tags: [Freljord, Ashe]
  text: "When you play me, choose an opponent. They reveal their hand. Choose a card revealed this way and banish it. When they hold, return it to their hand (even if I'm no longer on the board)."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:ogn-240",
		"rb:ogn-270",
		"rb:rad-144",
		"rb:sfd-154",
		"rb:sfd-177",
		"rb:sfd-197",
		"rb:sfd-198",
		"rb:sfd-210",
		"rb:unl-169",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(card("rb:ogn-240").auras[0].per.is_some());
	assert!(matches!(
		card("rb:sfd-198").effect,
		Some(Effect::Token { ready_first: 2, .. })
	));
	assert!(card("rb:sfd-197").activated[0].condition.is_some());
	assert_eq!(card("rb:sfd-177").triggers[0].when, When::ATTACK);
	assert_eq!(card("rb:sfd-210").triggers[0].when, When::CONQUER);
}

#[test]
fn reads_sett_batch() {
	let library = import_sets([r#"
- id: ogn-232
  name: "Fiora, Victorious"
  type: Unit
  supertype: Champion
  domains: [Order]
  energy: 4
  might: 4
  tags: [Fiora, Demacia]
  text: "While I'm [Mighty], I have [Deflect], [Ganking], and [Shield]. (I'm Mighty while I have 5+ :rb_might:.)"
- id: unl-106
  name: Repulse
  type: Spell
  domains: [Body]
  energy: 1
  power: 1
  text: "[Reaction] (Play any time, even before spells and abilities resolve.)\nChoose a friendly unit at a battlefield. Counter an enemy spell or ability that chooses it and no other friendly unit."
- id: ogn-207
  name: Call to Glory
  type: Spell
  domains: [Order]
  energy: 3
  text: "[Reaction] (Play any time, even before spells and abilities resolve.)\nAs you play this, you may spend a buff as an additional cost. If you do, ignore this spell's cost.\nGive a unit +3 :rb_might: this turn."
- id: rad-010
  name: Forbidden Technique
  type: Spell
  domains: [Fury]
  energy: 2
  text: "Ready a unit.\nWhen you play a card with Energy cost :rb_energy_7: or more, you may play this from your trash for :rb_energy_1::rb_rune_fury::rb_rune_fury:. Banish this."
- id: rad-143
  name: "Mordekaiser, Iron Revenant"
  type: Legend
  domains: [Fury, Order]
  tags: [Mordekaiser]
  text: "[Reaction][>] Banish a unit or gear from your trash, :rb_exhaust:: [Add] :rb_rune_rainbow:. Spend this Power only to play units or gear. (Abilities that add resources can't be reacted to.)"
- id: unl-025
  name: Undying Legion
  type: Unit
  domains: [Fury]
  energy: 3
  might: 3
  tags: [Spirit, Shadow Isles]
  text: "[Legion][>] You may play me from your trash for :rb_energy_3::rb_rune_fury:. (Get the effect if you've played another card this turn.)"
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:ogn-232",
		"rb:unl-106",
		"rb:ogn-207",
		"rb:rad-010",
		"rb:rad-143",
		"rb:unl-025",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert_eq!(card("rb:ogn-232").auras[0].conditions.len(), 1);
	assert!(matches!(
		card("rb:unl-106").effect,
		Some(Effect::Counter {
			chooses: Some(_),
			..
		})
	));
	assert!(card("rb:ogn-207").cost_action.is_some());
	assert_eq!(card("rb:rad-010").trash_triggers.len(), 1);
	assert!(card("rb:rad-143").activated[0].banish);
	assert!(card("rb:unl-025").flow_if.is_some());
}

#[test]
fn reads_boss_batch() {
	let library = import_sets([r#"
- id: ogn-269
  name: "Sett, The Boss"
  type: Legend
  domains: [Body, Order]
  tags: [Sett]
  text: "When a buffed unit you control would die, you may pay :rb_rune_rainbow: and exhaust me to spend its buff and recall it exhausted instead. (Send it to base. This isn't a move.)\nWhen you conquer, ready me."
- id: ven-134
  name: "Kayle, Justified"
  type: Unit
  supertype: Champion
  domains: [Order]
  energy: 3
  might: 3
  tags: [Mount Targon, Kayle]
  text: "[Empower] :rb_energy_3: (:rb_energy_3:: Empower me.)\nI can be [Empowered] up to three times.\nI have +2 :rb_might: for each time I'm [Empowered].\nWhile I'm [Empowered] three times, I have [Deflect 3] and [Ganking]."
- id: ven-163
  name: Risen Altar
  type: Battlefield
  domains: [Colorless]
  text: "[Empower] costs of your units here cost :rb_energy_1: or :rb_rune_rainbow: less."
- id: unl-158
  name: Shepherd's Heirloom
  type: Gear
  domains: [Order]
  energy: 2
  tags: [Equipment]
  text: "When you play this, gain 1 XP.\n[Equip] — Spend 1 XP (Pay the cost: Attach this to a unit you control.)"
  equipment:
    might: 2
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in ["rb:ogn-269", "rb:ven-134", "rb:ven-163", "rb:unl-158"] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(card("rb:ogn-269").replacements[0].filter.buffed);
	assert_eq!(card("rb:ven-134").auras.len(), 2);
	assert_eq!(card("rb:ven-163").cost_changes[0].of, CostOf::Empower);
	assert!(
		card("rb:unl-158")
			.activated
			.iter()
			.any(|ability| ability.xp == 1)
	);
}

#[test]
fn reads_copy_batch() {
	let library = import_sets([r#"
- id: ven-137
  name: Shady Spectacles
  type: Gear
  domains: [Order]
  energy: 4
  tags: [Equipment]
  text: "[Equip] :rb_energy_1::rb_rune_order: (:rb_energy_1::rb_rune_order:: Attach this to a unit you control.)\nAs this is attached to a unit, choose another friendly unit. The equipped unit becomes a copy of that unit for as long as this is attached to it."
  equipment:
    text: "(I am a copy of the chosen unit.)"
- id: unl-200
  name: Mirror Image
  type: Spell
  supertype: Signature
  domains: [Mind, Order]
  energy: 3
  power: 2
  tags: [LeBlanc]
  text: "Choose a unit. Play a ready Reflection unit token to your base. It becomes a copy of that unit. Give it [Temporary]. (Kill it at the start of its controller's Beginning Phase, before scoring.)"
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in ["rb:ven-137", "rb:unl-200"] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(matches!(
		&card("rb:ven-137").activated[0].effect,
		Effect::Then { steps } if matches!(steps[1], Effect::BecomeCopy { attached: true, .. })
	));
	assert!(matches!(&card("rb:unl-200").effect, Some(Effect::Then { steps }) if steps.len() == 3));
}

#[test]
fn reads_elder_batch() {
	let library = import_sets([r#"
- id: unl-118
  name: Elder Dragon
  type: Unit
  domains: [Body]
  energy: 12
  power: 4
  might: 10
  tags: [Dragon, Demacia]
  text: "Any amount of your damage is enough to kill enemy units.\nWhen you play me, choose up to one enemy unit at each location. Deal 1 to them."
- id: sfd-109
  name: "Akshan, Mischievous"
  type: Unit
  supertype: Champion
  domains: [Body]
  energy: 4
  might: 4
  tags: [Akshan, Shurima, Sentinel]
  text: "[Weaponmaster]\nYou may pay :rb_rune_body::rb_rune_body: as an additional cost to play me.\nWhen you play me, if you paid the additional cost, move an enemy gear to your base. You control it until I leave the board. If it's an Equipment, attach it to me."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in ["rb:unl-118", "rb:sfd-109"] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(card("rb:unl-118").has_keyword(Keyword::AnyDamageKills));
	assert!(matches!(
		card("rb:unl-118").triggers[0].effect,
		Effect::UpTo {
			each_location: true,
			..
		}
	));
	assert!(card("rb:sfd-109").additional.is_some());
	assert!(
		card("rb:sfd-109")
			.triggers
			.iter()
			.any(|trigger| matches!(trigger.effect, Effect::Borrow { .. }))
	);
}

#[test]
fn reads_leblanc_batch() {
	let library = import_sets([r#"
- id: unl-210
  name: Forbidding Waste
  type: Battlefield
  domains: [Colorless]
  text: "While a unit here is defending alone, it has -2 :rb_might:. (It's alone if there are no other friendly units here.)"
- id: rad-067
  name: Clocktower Guardian
  type: Unit
  domains: [Mind]
  energy: 8
  power: 2
  might: 8
  tags: [Mech]
  text: "When you play me or when I hold, [Predict 3].\n[Deathknell][>] Banish the top card of your Main Deck. You may play it, ignoring its Energy cost."
- id: sfd-165
  name: Glasc Mixologist
  type: Unit
  domains: [Order]
  energy: 5
  power: 1
  might: 5
  tags: [Zaun]
  text: "[Deathknell] — You may play a unit with cost no more than :rb_energy_3: and no more than :rb_rune_rainbow: from your trash, ignoring its cost. (When I die, get the effect.)"
- id: ogn-236
  name: "Karthus, Eternal"
  type: Unit
  supertype: Champion
  domains: [Order]
  energy: 3
  power: 1
  might: 3
  tags: [Spirit, Karthus, Shadow Isles]
  text: "Your [Deathknell] effects trigger an additional time."
- id: unl-199
  name: "LeBlanc, Deceiver"
  type: Legend
  domains: [Mind, Order]
  tags: [LeBlanc]
  text: "When you conquer or hold, you may discard 1 and exhaust me to play a ready Reflection unit token there. It becomes a copy of another unit there. Give it [Temporary]."
- id: unl-090
  name: "LeBlanc, Everywhere at Once"
  type: Unit
  supertype: Champion
  domains: [Mind]
  energy: 4
  might: 4
  tags: [Noxus, LeBlanc]
  text: "[Backline] (I must be assigned combat damage last.)\nYour [Temporary] effects at my battlefield don't trigger."
- id: unl-172
  name: "LeBlanc, Fragmented"
  type: Unit
  supertype: Champion
  domains: [Order]
  energy: 3
  power: 1
  might: 3
  tags: [Noxus, LeBlanc]
  text: "[Assault] (+1 :rb_might: while I'm an attacker.)\n[Deathknell][>] Draw 1. If it's your Beginning Phase, draw 2 instead. (When I die, get the effect.)"
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:unl-210",
		"rb:rad-067",
		"rb:sfd-165",
		"rb:ogn-236",
		"rb:unl-199",
		"rb:unl-090",
		"rb:unl-172",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert_eq!(card("rb:unl-210").auras[0].grant.less, 2);
	assert!(matches!(
		card("rb:rad-067").triggers.last().unwrap().effect,
		Effect::Dig {
			take: DigTake::PlayIgnoringEnergy,
			rest: DigRest::Banish,
			..
		}
	));
	assert!(matches!(
		card("rb:sfd-165").triggers[0].effect,
		Effect::May { .. }
	));
	assert!(card("rb:ogn-236").has_keyword(Keyword::DeathknellTwice));
	assert_eq!(card("rb:unl-199").triggers.len(), 2);
	assert_eq!(
		card("rb:unl-090").prohibitions[0].cant,
		Act::TriggerTemporary
	);
	assert!(matches!(
		card("rb:unl-172").triggers[0].effect,
		Effect::If { .. }
	));
}

#[test]
fn reads_jayce_batch() {
	let library = import_sets([r#"
- id: ven-150
  name: Acceleration Gate
  type: Spell
  supertype: Signature
  domains: [Mind, Body]
  energy: 3
  power: 1
  tags: [Jayce]
  text: "Ready up to 4 units, gear, and/or runes."
- id: ogn-138
  name: Catalyst of Aeons
  type: Spell
  domains: [Body]
  energy: 4
  text: "Channel 2 runes exhausted. If you couldn't channel 2 runes this way, draw 1."
- id: unl-104
  name: Gentle Gemdragon
  type: Unit
  domains: [Body]
  energy: 8
  might: 8
  tags: [Dragon, Mount Targon]
  text: "When you play me or another Dragon, ready up to 2 runes."
- id: ogn-140
  name: Herald of Scales
  type: Unit
  domains: [Body]
  energy: 4
  might: 3
  tags: [Mount Targon]
  text: "Your Dragons' Energy costs are reduced by :rb_energy_2:, to a minimum of :rb_energy_1:."
- id: ven-068
  name: "Jayce, Brilliant Inventor"
  type: Unit
  supertype: Champion
  domains: [Mind]
  energy: 6
  power: 1
  might: 6
  tags: [Jayce, Piltover]
  text: "When you play me or the first time you play a non-token gear each turn, you may ready something besides me that's exhausted."
- id: ven-053
  name: Otterpus
  type: Unit
  domains: [Mind]
  energy: 2
  might: 2
  tags: [Bandle City]
  text: "If a player would score 1 point from conquering or holding during their first or second turn, they draw 1 instead."
- id: ven-075
  name: Platewyrm Egg
  type: Gear
  domains: [Body]
  energy: 3
  text: "This enters exhausted.\n[Empower] — :rb_energy_1:, :rb_exhaust: (Pay the cost: Empower this. Use only if not Empowered.)\n[Reaction][>] :rb_exhaust:: [Add] :rb_energy_1:. If this is [Empowered], [Add] :rb_energy_2: instead."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:ven-150",
		"rb:ogn-138",
		"rb:unl-104",
		"rb:ogn-140",
		"rb:ven-068",
		"rb:ven-053",
		"rb:ven-075",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(matches!(
		card("rb:ven-150").effect,
		Some(Effect::UpTo { count: 4, .. })
	));
	assert!(matches!(card("rb:ogn-138").effect, Some(Effect::If { .. })));
	assert_eq!(card("rb:unl-104").triggers.len(), 2);
	assert_eq!(card("rb:ogn-140").cost_changes[0].energy, -2);
	assert!(card("rb:ven-068").triggers[1].once_per_turn);
	assert!(card("rb:ven-053").has_keyword(Keyword::EarlyScoreDraws));
	assert!(
		card("rb:ven-075")
			.activated
			.iter()
			.any(|ability| ability.exhaust && matches!(ability.effect, Effect::Empower { .. }))
	);
}

#[test]
fn reads_meta_blockers_943() {
	let library = import_sets([r#"
- id: ogn-220
  name: Facebreaker
  type: Spell
  domains: [Order]
  energy: 2
  text: "[Action] (Play on your turn or in showdowns.)\nStun a friendly unit and an enemy unit at the same battlefield. (They don't deal combat damage this turn.)"
- id: ogn-246
  name: "Viktor, Leader"
  type: Unit
  supertype: Champion
  domains: [Order]
  energy: 4
  power: 1
  might: 4
  tags: [Viktor, Zaun]
  text: "When another non-Recruit unit you control dies, play a 1 :rb_might: Recruit unit token into your base."
- id: rad-158
  name: Black Market
  type: Battlefield
  domains: [Colorless]
  text: ":rb_rune_rainbow::rb_rune_rainbow:: Draw 1. Each player may use this ability once on their turn (even if they don't control this battlefield)."
- id: sfd-147
  name: Downwell
  type: Spell
  domains: [Chaos]
  energy: 8
  power: 2
  text: "Return all units and gear to their owners' hands."
- id: unl-023
  name: "Katarina, Reckless"
  type: Unit
  supertype: Champion
  domains: [Fury]
  energy: 5
  power: 1
  might: 5
  tags: [Katarina, Noxus]
  text: "When you hide a card, ready me."
- id: ven-141
  name: "Renekton, Butcher of the Sands"
  type: Legend
  domains: [Fury, Body]
  tags: [Renekton]
  text: "[Reaction][>] :rb_rune_rainbow::rb_rune_rainbow:, :rb_exhaust:: [Add] :rb_energy_2:. Spend this Energy only to play units or activated abilities of units."
- id: ven-158
  name: "Heisho, Shell of the World"
  type: Battlefield
  domains: [Colorless]
  text: "Players ignore [Deflect] while paying for spells and abilities choosing something here."
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in [
		"rb:ogn-220",
		"rb:ogn-246",
		"rb:rad-158",
		"rb:sfd-147",
		"rb:unl-023",
		"rb:ven-141",
		"rb:ven-158",
	] {
		assert!(!card(id).partial, "{id}");
	}
	assert!(matches!(
		card("rb:ogn-220").effect,
		Some(Effect::SameBattlefield { .. })
	));
	let leader = &card("rb:ogn-246").triggers[0];
	assert_eq!(leader.when.filter.not_tag, Tag::new("Recruit"));
	let market = &card("rb:rad-158").activated[0];
	assert!(market.any_player && market.once_per_turn);
	assert!(matches!(
		card("rb:sfd-147").effect,
		Some(Effect::Each { .. })
	));
	assert_eq!(card("rb:unl-023").triggers[0].when, When::YOU_HIDE);
	assert!(matches!(
		card("rb:ven-141").activated[0].effect,
		Effect::Add {
			energy: 2,
			only: Some(AddOnly::Units),
			..
		}
	));
	assert_eq!(card("rb:ven-158").cost_changes[0].of, CostOf::Deflect);
}

#[test]
fn reads_meta_blockers_944() {
	let library = import_sets([r#"
- id: rad-020
  name: "Mordekaiser, Twice Slain"
  type: Unit
  supertype: Champion
  domains: [Fury]
  energy: 7
  power: 1
  might: 5
  tags: [Noxus, Mordekaiser]
  text: "[Accelerate] (You may pay :rb_energy_1::rb_rune_fury: as an additional cost to have me enter ready.)\n[Assault 3] (+3 :rb_might: while I'm an attacker.)\nOnce each turn, if I would die, you may kill a friendly unit to heal me, exhaust me, and recall me instead."
- id: rad-033
  name: "Command: Attack"
  type: Spell
  domains: [Calm]
  energy: 1
  power: 1
  text: "Choose one —\n• Move a friendly gear with [Deploy] to a battlefield.\n• Look at the top 5 cards of your Main Deck. You may reveal a gear from among them and draw it. Recycle the rest."
- id: sfd-175
  name: Undertitan
  type: Unit
  domains: [Order]
  energy: 6
  power: 1
  might: 5
  tags: [The Void]
  text: "When you play me, give your other units +2 :rb_might: this turn.\nAs I'm revealed from your deck, [Add] :rb_energy_2:."
- id: ven-114
  name: Kharox
  type: Unit
  domains: [Chaos]
  energy: 6
  might: 5
  tags: [Spirit, Shadow Isles]
  text: "[Empower] :rb_energy_6::rb_rune_chaos::rb_rune_chaos: (:rb_energy_6::rb_rune_chaos::rb_rune_chaos:: Empower me. Use only if not Empowered.)\nWhen I become [Empowered], choose an opponent. They [Burn 3]. Then you may do this: Choose a unit in their trash and play it, ignoring its cost. (To Burn 3, they put the top 3 cards of their Main Deck into their trash.)"
"#])
		.unwrap();
	let card = |id: &str| library.pool.get(&CardId::new(id)).unwrap();
	for id in ["rb:rad-020", "rb:rad-033", "rb:sfd-175", "rb:ven-114"] {
		assert!(!card(id).partial, "{id}");
	}
	let twice = &card("rb:rad-020").replacements[0];
	assert!(twice.once_per_turn && twice.kill_other);
	assert!(matches!(
		card("rb:rad-033").effect,
		Some(Effect::Choose { ref one, .. }) if one.len() == 2
	));
	assert_eq!(card("rb:sfd-175").keyword_value(Keyword::RevealAdds), 2);
	assert_eq!(card("rb:ven-114").triggers[0].when, When::BECOMES_EMPOWERED);
}

/// "Kill all gear", "Return all units and gear": the instruction takes what the group holds.
#[test]
fn a_group_of_gear_is_taken_by_its_instruction() {
	for text in [
		"Kill all gear.",
		"Return all units and gear to their owners' hands.",
		"Kill all units.",
	] {
		let effect = parse_effect(text).unwrap();
		assert!(matches!(effect, Effect::Each { .. }), "{text}: {effect:?}");
		assert!(!effect.misses_its_group(), "{text}: {effect:?}");
	}
	let wrong = Effect::Each {
		group: Query::from(TargetKind::ANY_GEAR),
		effect: Box::new(Effect::Kill {
			target: TargetKind::ANY_UNIT,
		}),
		weaker_than: None,
	};
	assert!(wrong.misses_its_group());
}
