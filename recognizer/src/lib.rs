//! # arbiter-x-kernel-rift-recognizer
//!
//! The text recognizer: turns each card read by `arbiter-x-kernel-rift-printings` (the card list, one YAML
//! file per main set) into a [`CardDef`], reading its printed text line by line. A line it
//! does not understand marks the card `partial`, and that text does nothing in game.
//!
//! This is a build-time tool. `arbiter-x-kernel-rift-cli pack build` runs it once to write a card pack; games then
//! load the pack, and the engine (`arbiter-x-kernel-rift`) never links this crate. The lines left unread
//! are kept ([`unread_lines`]; `arbiter-x-kernel-rift-cli pack unread` lists them), and
//! `AX_IMPORT_DEBUG=1` prints each on stderr as it is met.

#![forbid(unsafe_code)]

use arbiter_x_kernel::CardId;
use arbiter_x_kernel::vocab::Bounds;
use arbiter_x_kernel_rift::cards::{
	Act, Activated, AddOnly, Amount, Aura, CardDef, CardPool, CardType, Check, Chooses, Condition,
	ConditionExt, Cost, CostAction, CostChange, Count, DigRest, DigTake, Discount, Domain, Effect,
	Grant, Keyword, Moment, MoveTo, On, PlayCost, PlayFilter, Power, Prohibition, PutTo, Query,
	Replacement, ShowOff, ShownValue, Side, SpellExhaust, Subject, Tag, TargetFilter, TargetKind,
	TargetPlace, TokenSpec, Trigger, When, gated,
};
use arbiter_x_kernel_rift::library::CardLibrary;
use arbiter_x_kernel_rift_printings::{CardEntry, Printings, clean_text};

mod activated;
mod auras;
mod conditions;
mod convert;
mod costs;
mod digs_and_plays;
mod effects;
mod errata;
mod keywords;
mod manual;
mod pairs_and_players;
mod single;
mod targets;
/// This library's name and version, for a page or a report that lists what a program is
/// built from.
pub const fn version_info() -> (&'static str, &'static str) {
	(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests;
mod tokens;
mod triggers;
mod unread;

use activated::*;
use auras::*;
use conditions::*;
use convert::*;
use costs::*;
use digs_and_plays::*;
use effects::*;
pub use errata::unused_errata;
use keywords::*;
use manual::*;
pub use manual::{manual_texts, unused_manual_lines};
use pairs_and_players::*;
use single::*;
use targets::*;
use tokens::*;
use triggers::*;
use unread::note_unread;
pub use unread::{Unread, unread_lines};

/// Recognizes every card of `printings`.
pub fn recognize(printings: &Printings) -> CardLibrary {
	MANUAL_SEEN.with(|seen| seen.borrow_mut().clear());
	errata::ERRATA_SEEN.with(|seen| seen.borrow_mut().clear());
	unread::UNREAD.with(|lines| lines.borrow_mut().clear());
	let mut pool = CardPool::new();
	for card in printings.cards.values() {
		let fixed = errata::apply(card);
		if let Some(def) = convert(fixed.as_ref().unwrap_or(card)) {
			pool.insert(def);
		}
	}
	CardLibrary {
		pool: pool.into(),
		by_name: printings.by_name.clone(),
	}
}

/// Reads and recognizes every card file under `dir` (see [`Printings::load_dir`]).
pub fn load_dir(dir: &std::path::Path) -> Result<CardLibrary, String> {
	Ok(recognize(&Printings::load_dir(dir)?))
}

/// Recognizes set files (YAML lists of cards).
pub fn import_sets<'a>(files: impl IntoIterator<Item = &'a str>) -> Result<CardLibrary, String> {
	let mut printings = Printings::default();
	printings.add_sets(files)?;
	Ok(recognize(&printings))
}
