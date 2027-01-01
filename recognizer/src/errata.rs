//! Errata: the card list carries the printed text (the tcgexplorer catalogue), so an
//! erratum that changes what the recognizer reads is applied here, before the text is read, by
//! swapping the printed clause for the errata wording (`games/riftbound/data/docs/tournament-errata-bans.md`, section 5). The
//! pack's text then shows the errata wording too; a card that plays the same keeps its printed text. `pack build` fails on an entry whose clause no card has.

use std::cell::RefCell;

use arbiter_x_kernel_rift_printings::CardEntry;

/// (card name, printed clause, errata clause).
pub(super) const ERRATA: &[(&str, &str, &str)] = &[
	// SFD, 2026-01-14 (rules: errata).
	(
		"Blood Rush",
		"Give a unit [Assault 2].",
		"Give a unit [Assault 2] this turn.",
	),
	(
		"Janna, Savior",
		"then move an enemy unit from here to its base.",
		"then move up to one enemy unit from here to its base.",
	),
	(
		"Deathgrip",
		"Kill a friendly unit to give +:rb_might: equal to its Might to another friendly unit this turn. Draw 1.",
		"Kill a friendly unit. If you do, give +:rb_might: equal to its Might to another friendly unit this turn.\nDraw 1.",
	),
	(
		"Yone, Blademaster",
		"When I conquer an open battlefield,",
		"When I conquer a battlefield that was uncontrolled,",
	),
	(
		"Rek'Sai, Void Burrower",
		"You may play one. Then recycle the rest.",
		"You may banish one, then play it. Recycle the rest.",
	),
	(
		"Void Rush",
		"You may play one of them, reducing its cost by :rb_energy_2:. Draw any you did not play this way.",
		"You may banish one, then play it, reducing its cost by :rb_energy_2:. Draw any you didn't banish.",
	),
	// RAD, 2026-10-09.
	(
		"Elnuk Herd",
		"give another friendly unit +3",
		"give a friendly unit +3",
	),
	// SFD, 2026-01-14.
	(
		"Kato the Arm",
		"give a friendly unit my keywords",
		"give another friendly unit my keywords",
	),
	// OGN, 2025-10-28.
	(
		"Zhonya's Hourglass",
		"The next time a friendly unit would die, kill this instead. Recall that unit exhausted.",
		"If a friendly unit would die, kill this instead. Heal that unit, exhaust it, and recall it.",
	),
	(
		"Teemo, Strategist",
		"When I defend or I'm played from [Hidden], reveal the top 5 cards of your Main Deck. Deal 1 to an enemy unit here for each card with [Hidden], then recycle them.",
		"When I defend, choose an enemy unit here and reveal the top 5 cards of your Main Deck. Deal 1 to that unit for each card with [Hidden] revealed this way, then recycle the revealed cards.",
	),
	(
		"Highlander",
		"The next time it dies this turn, recall it exhausted instead.",
		"The next time it would die this turn, heal it, exhaust it, and recall it instead.",
	),
	(
		"Sett, The Boss",
		"When a buffed unit you control would die, you may pay :rb_rune_rainbow: and exhaust me to spend its buff and recall it exhausted instead.",
		"If a buffed unit you control would die, you may pay :rb_rune_rainbow:, exhaust me, and spend its buff to heal it, exhaust it, and recall it instead.",
	),
	(
		"Promising Future",
		"chooses one, then recycles the rest.",
		"banishes one of them, then recycles the rest.",
	),
	(
		"Jax, Unmatched",
		"Each Equipment in your hand has [Quick-Draw]. (It gains",
		"Your Equipment everywhere have [Quick-Draw]. (Each gains",
	),
	(
		"Nocturne, Horrifying",
		"When you look at cards from the top of your deck (and don't draw them) and see me, you may play me for :rb_rune_rainbow:.",
		"As you look at or reveal me from the top of your deck, you may banish me. If you do, you may play me for :rb_rune_rainbow:.",
	),
	(
		"Dazzling Aurora",
		"until you reveal a unit. Play it, ignoring its cost, and recycle the rest.",
		"until you reveal a unit and banish it. Play it, ignoring its cost, and recycle the rest.",
	),
	(
		"Portal Rescue",
		"Banish a friendly unit, then play it to base, ignoring its cost.",
		"Banish a friendly unit, then its owner plays it to their base, ignoring its cost.",
	),
	(
		"Sona, Harmonious",
		"While I'm at a battlefield, ready 4 friendly runes at the end of your turn.",
		"At the end of your turn, if I'm at a battlefield, ready up to 4 friendly runes.",
	),
	(
		"Annie, Dark Child (Starter)",
		"At the end of your turn, ready 2 runes.",
		"At the end of your turn, ready up to 2 runes.",
	),
	(
		"Targon's Peak",
		"ready 2 runes at the end of this turn.",
		"ready up to 2 runes at the end of this turn.",
	),
	(
		"Tideturner",
		"you may choose a friendly unit.",
		"you may choose a unit you control at another location.",
	),
];

thread_local! {
	/// The errata entries applied during this recognition (checked by `unused_errata`).
	pub(super) static ERRATA_SEEN: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

/// The card with its errata applied, if it has one.
pub(super) fn apply(card: &CardEntry) -> Option<CardEntry> {
	let text = card.text.as_deref()?;
	let (index, (_, old, new)) = ERRATA
		.iter()
		.enumerate()
		.find(|(_, (name, old, _))| card.name.trim() == *name && text.contains(old))?;
	ERRATA_SEEN.with(|seen| seen.borrow_mut().push(index));
	let mut fixed = card.clone();
	fixed.text = Some(text.replacen(old, new, 1));
	Some(fixed)
}

/// The errata entries no card matched in the last recognition.
pub fn unused_errata() -> Vec<&'static str> {
	ERRATA_SEEN.with(|seen| {
		let seen = seen.borrow();
		ERRATA
			.iter()
			.enumerate()
			.filter(|(index, _)| !seen.contains(index))
			.map(|(_, (name, _, _))| *name)
			.collect()
	})
}
