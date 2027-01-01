//! Tests of a card entry read whole: stats, keywords, decks by name, and what reviews fixed.

use crate::*;
use arbiter_x_kernel_rift::library::parse_deck;

const PAGE: &str = r#"
- id: ogn-1
  name: Jinx, Loose Cannon
  type: Legend
  domains: [Fury, Chaos]
  text: Something the engine does not do.
- id: ogn-2
  name: Jinx, Demolitionist
  type: Unit
  supertype: Champion
  domains: [Fury]
  energy: 3
  might: 3
  text: "[Assault 2] (+2 :rb_might: while I'm an attacker.)\nWhen you play me, deal 1 to an enemy unit."
- id: ogn-3
  name: Zap
  type: Spell
  domains: [Chaos]
  energy: 1
  text: "[Reaction] (Play any time.)\nDeal 2 to a unit."
- id: ogn-4
  name: Fury Rune
  type: Rune
  supertype: Basic
  domains: [Fury]
- id: ogn-5
  name: Zaun Warrens
  type: Battlefield
  domains: [Colorless]
"#;

#[test]
fn imports_stats_keywords_and_simple_effects() {
	let library = import_sets([PAGE]).unwrap();
	let jinx = library.pool.get(&CardId::new("rb:ogn-2")).unwrap();
	assert!(jinx.champion);
	assert_eq!((jinx.energy_cost, jinx.might), (3, Some(3)));
	assert_eq!(jinx.keywords, vec!["assault:2"]);
	assert_eq!(jinx.triggers.len(), 1);
	assert_eq!(jinx.triggers[0].when, When::PLAYED);
	assert!(!jinx.partial);
	let zap = library.pool.get(&CardId::new("rb:ogn-3")).unwrap();
	assert_eq!(zap.keywords, vec!["reaction"]);
	assert_eq!(
		zap.effect,
		Some(Effect::Deal {
			amount: Amount::Fixed(2),
			target: TargetKind::ANY_UNIT
		})
	);
	let legend = library.pool.get(&CardId::new("rb:ogn-1")).unwrap();
	assert!(legend.partial);
	assert_eq!(
		legend.text.as_deref(),
		Some("Something the engine does not do.")
	);
}

#[test]
fn parses_a_deck_list_by_name() {
	let library = import_sets([PAGE]).unwrap();
	let deck = parse_deck(
			"# comment\nLegend\n1 Jinx, Loose Cannon\nChampion\n1 Jinx, Demolitionist\nMain Deck\n3 Zap (OGN-3/298)\nBattlefields\n1 Zaun Warrens\nRune Pool\n6 Fury Rune\nSideboard\n2 Zap\nTokens\n2 Nothing Real",
			&library,
		)
		.unwrap();
	assert_eq!(deck.legend, CardId::new("rb:ogn-1"));
	assert_eq!(deck.main_deck.len(), 3);
	assert_eq!(deck.rune_deck.len(), 6);
	assert_eq!(deck.sideboard.len(), 2);
	assert!(parse_deck("Legend\n1 Nobody", &library).is_err());
}

#[test]
fn review_fixes() {
	// A tag condition keeps its case with a minimum.
	let discount =
		parse_discount("This costs {2} less if you control a Mech, to a minimum of {1}.")
			.expect("read");
	assert_eq!(discount.minimum, 1);
	assert!(discount.condition.is_some());
	// Characters whose lowercase has another byte length don't shift the slices (no panic).
	assert!(parse_discount("If \u{212A}\u{2014}, this costs {1} less.").is_none());
	// Pairs are units only, "two friendly units here" included.
	assert_eq!(
		parse_effect(
			"Choose a gear and an enemy unit. They deal damage equal to their Mights to each other."
		),
		None
	);
	assert_eq!(
		parse_effect(
			"Choose two friendly units here. They deal damage equal to their Mights to each other."
		),
		Some(Effect::Trade {
			target: TargetKind::FRIENDLY_UNIT_HERE,
			other: TargetKind::FRIENDLY_UNIT_HERE,
		})
	);
	// "when you conquer" is a legend's opening, also behind "Once each turn".
	let library = import_sets([r#"
- id: ogn-9
  name: Eager Squire
  type: Unit
  domains: [Fury]
  energy: 2
  might: 2
  text: "Once each turn, when you conquer, draw 1."
"#])
	.unwrap();
	let squire = library.pool.get(&CardId::new("rb:ogn-9")).unwrap();
	assert!(squire.partial);
	assert!(squire.triggers.is_empty());
}
