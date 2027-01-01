//! The lines no reader understood, kept as the cards are read: what a pack build leaves
//! `partial`, for the tools that rank the work left (`arbiter-x-kernel-rift-cli pack unread`).

use std::cell::RefCell;
use std::fmt;

/// A line of a card's text the recognizer did not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unread {
	/// The card's id in the card list (`ogn-123`).
	pub card: String,
	/// The card's type, or `Equipment` for a line of what an Equipment grants.
	pub kind: String,
	pub line: String,
}

/// `UNPARSED`, the card, its type and the line, tab-separated: the form the scripts read.
impl fmt::Display for Unread {
	fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(out, "UNPARSED\t{}\t{}\t{}", self.card, self.kind, self.line)
	}
}

std::thread_local! {
	/// The lines left unread since the last [`recognize`](crate::recognize) on this thread.
	pub(super) static UNREAD: RefCell<Vec<Unread>> = const { RefCell::new(Vec::new()) };
}

/// Notes a line no reader understood; `AX_IMPORT_DEBUG=1` also prints it on stderr.
pub(super) fn note_unread(card: &str, kind: impl fmt::Debug, line: &str) {
	let unread = Unread {
		card: card.to_string(),
		kind: format!("{kind:?}"),
		line: line.to_string(),
	};
	if std::env::var_os("AX_IMPORT_DEBUG").is_some() {
		eprintln!("{unread}");
	}
	UNREAD.with(|lines| lines.borrow_mut().push(unread));
}

/// The lines left unread by the last [`recognize`](crate::recognize) on this thread, in the
/// order they were met.
pub fn unread_lines() -> Vec<Unread> {
	UNREAD.with(|lines| lines.borrow().clone())
}
