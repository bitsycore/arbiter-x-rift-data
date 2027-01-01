//! Hand-read lines: the wordings found on one card only. They are data, kept with Riot's
//! material (`games/riftbound/data/recognizer/manual.yaml`, built into this crate): each entry
//! gives the exact text of a line (reminder text stripped; several texts when printings
//! differ) and what it gives the card, written as in a pack.

use std::collections::HashMap;
use std::sync::LazyLock;

use super::*;

/// "When a player plays a non-token unit here".
pub(super) const PLAYED_HERE_NON_TOKEN: When = When {
	filter: TargetFilter {
		non_token: true,
		..TargetFilter::NONE
	},
	..When::PLAYED_HERE
};

/// One entry of `manual.yaml`.
#[derive(serde::Deserialize)]
struct Entry {
	lines: Vec<String>,
	gives: Manual,
}

/// The table: every text in the file's order, and what each gives.
struct Table {
	texts: Vec<String>,
	by_text: HashMap<String, Manual>,
}

static TABLE: LazyLock<Table> = LazyLock::new(|| {
	let entries: Vec<Entry> =
		serde_norway::from_str(include_str!("../manual.yaml")).expect("manual.yaml reads");
	let mut table = Table {
		texts: Vec::new(),
		by_text: HashMap::new(),
	};
	for entry in entries {
		for line in entry.lines {
			table.texts.push(line.clone());
			table.by_text.insert(line, entry.gives.clone());
		}
	}
	table
});

/// Lines read by hand: wordings found on one card only, written in `manual.yaml` rather than
/// taught to the general readers. A spell line gives its effect, a permanent's line its
/// trigger. Every line it reads is noted, so a pack build can tell which entries matched no
/// card ([`unused_manual_lines`]).
pub(super) fn manual_line(line: &str) -> Option<Manual> {
	let manual = TABLE.by_text.get(line)?.clone();
	MANUAL_SEEN.with(|seen| seen.borrow_mut().insert(line.to_string()));
	Some(manual)
}

std::thread_local! {
	/// The `manual.yaml` texts matched since the last [`recognize`] on this thread.
	pub(super) static MANUAL_SEEN: std::cell::RefCell<std::collections::BTreeSet<String>> =
		const { std::cell::RefCell::new(std::collections::BTreeSet::new()) };
}

/// `manual.yaml` texts that may match no card of the catalogue (kept on purpose, say why
/// beside each). A stale entry anywhere else fails `pack build`: its card's text changed and
/// the card silently lost the behavior.
pub(super) const MANUAL_UNUSED_OK: &[&str] = &[];

/// Every text `manual.yaml` reads, in the file's order.
pub fn manual_texts() -> Vec<String> {
	TABLE.texts.clone()
}

/// The `manual.yaml` texts no card matched in the last [`recognize`] on this thread (less
/// the ones `MANUAL_UNUSED_OK` allows), sorted.
pub fn unused_manual_lines() -> Vec<String> {
	let seen = MANUAL_SEEN.with(|seen| seen.borrow().clone());
	let mut unused: Vec<String> = manual_texts()
		.into_iter()
		.filter(|text| !seen.contains(text) && !MANUAL_UNUSED_OK.contains(&text.as_str()))
		.collect();
	unused.sort();
	unused.dedup();
	unused
}

/// What a hand-read line gives.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Manual {
	Effect(Effect),
	Trigger(Box<Trigger>),
	/// A keyword the line stands for ("You may hide an additional card here.").
	Keyword(String),
	Aura(Aura),
	/// A trigger that works from the trash (`CardDef::trash_triggers`).
	TrashTrigger(Box<Trigger>),
	/// `CardDef::token_instead`.
	TokenInstead(TokenSpec),
	/// `CardDef::spell_exhaust`.
	SpellExhaust(SpellExhaust),
	Activated(Box<Activated>),
	/// A cost reduction (`CardDef::discounts`).
	Discount(Discount),
	/// Several triggers ("When you play me or when I attack, …").
	Triggers(Vec<Trigger>),
	/// `CardDef::adds_battlefield`.
	AddsBattlefield(CardId),
	/// `CardDef::flow` and `flow_if`: "[Legion] You may play me from your trash for {3}[Fury]."
	FromTrash(Cost, Condition),
	/// `CardDef::cost_action` and a discount while it is paid ("you may spend a buff as an
	/// additional cost. If you do, ignore this spell's cost.").
	OptionalCost(Box<CostAction>, Discount),
	/// "As this is attached to a unit, choose another friendly unit. The equipped unit becomes
	/// a copy of that unit for as long as this is attached to it.": its Equip abilities also
	/// choose the unit to copy.
	EquipCopy,
	/// A "would die" replacement (`CardDef::replacements`).
	Replacement(Box<Replacement>),
	/// `CardDef::name_tag`: "As you play this, name a tag."
	NameTag,
	/// `CardDef::name_spell`: "When you play me, name a spell."
	NameSpell,
	/// `CardDef::cost_changes`, then the ones it has while Empowered (rules: cost.change).
	CostChanges(Vec<CostChange>, Vec<CostChange>),
	/// `CardDef::prohibitions` (rules: prohibition).
	Prohibitions(Vec<Prohibition>),
	/// Card fields written as in a pack, merged into the card (lists are added to).
	Fields(serde_norway::Mapping),
	/// Read with the line before it ("[Legion] — Kill it now instead.").
	Covered,
	/// A tag the card has, or gives the unit it is attached to ("I am a Mech.").
	Tag(String),
}

/// Merges fields written as in a pack into a card: a list is added to, anything else is set.
pub(super) fn merge_fields(def: &mut CardDef, patch: serde_norway::Mapping) {
	use serde_norway::Value;
	let Ok(Value::Mapping(mut card)) = serde_norway::to_value(&*def) else {
		return;
	};
	merge_maps(&mut card, patch);
	*def = serde_norway::from_value(Value::Mapping(card)).expect("a card with manual fields");
}

/// A list is added to, a map merged key by key, anything else set.
fn merge_maps(card: &mut serde_norway::Mapping, patch: serde_norway::Mapping) {
	use serde_norway::Value;
	for (key, value) in patch {
		match (card.get_mut(&key), value) {
			(Some(Value::Sequence(old)), Value::Sequence(new)) => old.extend(new),
			(Some(Value::Mapping(old)), Value::Mapping(new)) => merge_maps(old, new),
			(_, value) => {
				card.insert(key, value);
			}
		}
	}
}
