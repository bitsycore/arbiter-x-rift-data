//! # arbiter-x-kernel-rift-printings
//!
//! Reads the card list at runtime: one YAML file per main set (`games/riftbound/data/cards/ogn.yaml`,
//! …; format in `games/riftbound/data/cards/README.md`). It gives each card's id, name, stats and
//! printed text, and nothing about what a card does: hosts use it to show printed text, and the
//! text recognizer (`arbiter-x-kernel-rift-recognizer`) reads behavior from it.
//!
//! Card text and art are Riot Games IP: never compiled in, always loaded from the user's files.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::path::Path;

use arbiter_x_kernel::CardId;
use arbiter_x_kernel::vocab::normalize_name;
use serde::Deserialize;

/// The main sets, oldest first. Promotional sets only reprint their cards with other art.
pub const MAIN_SETS: [&str; 6] = ["OGN", "OGS", "SFD", "UNL", "VEN", "RAD"];

/// One card of a set file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardEntry {
	/// The printing key of its first printing: `ogn-001-298`.
	pub id: String,
	pub name: String,
	/// Unit, Spell, Gear, Legend, Battlefield or Rune.
	#[serde(rename = "type")]
	pub card_type: String,
	/// The other printed types of a card of several ("Unit Gear": `also: [Gear]`).
	#[serde(default)]
	pub also: Vec<String>,
	/// Champion, Signature, Token or Basic.
	#[serde(default)]
	pub supertype: Option<String>,
	#[serde(default)]
	pub domains: Vec<String>,
	#[serde(default)]
	pub energy: Option<u32>,
	#[serde(default)]
	pub power: Option<u32>,
	#[serde(default)]
	pub might: Option<u32>,
	#[serde(default)]
	pub tags: Vec<String>,
	#[serde(default)]
	pub rarity: Option<String>,
	/// Rules text, with icons as `:rb_energy_1:`, `:rb_rune_fury:`, `:rb_might:`.
	#[serde(default)]
	pub text: Option<String>,
	/// Equipment: what the unit it is attached to gets.
	#[serde(default)]
	pub equipment: Option<EquipmentEntry>,
	/// Later printings of the same card in other main sets.
	#[serde(default)]
	pub reprints: Vec<String>,
}

/// What an Equipment gives the unit it is attached to.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EquipmentEntry {
	#[serde(default)]
	pub might: u32,
	#[serde(default)]
	pub text: Option<String>,
}

/// Turns card markup into readable text: `:rb_might:` → `Might`, `:rb_energy_2:` → `{2}`,
/// HTML line breaks → new lines.
pub fn clean_text(rich: &str) -> String {
	let mut text = rich
		.replace("<br />", "\n")
		.replace("<br/>", "\n")
		.replace("</p><p>", "\n")
		.replace("&gt;", ">")
		.replace("&lt;", "<")
		.replace("&amp;", "&")
		.replace("&#39;", "'")
		.replace("&quot;", "\"");
	// Strip the remaining tags.
	let mut out = String::with_capacity(text.len());
	let mut in_tag = false;
	for ch in text.chars() {
		match ch {
			'<' => in_tag = true,
			'>' if in_tag => in_tag = false,
			_ if !in_tag => out.push(ch),
			_ => {}
		}
	}
	text = out;
	// Icons.
	let mut out = String::with_capacity(text.len());
	let mut rest = text.as_str();
	while let Some(start) = rest.find(":rb_") {
		out.push_str(&rest[..start]);
		let after = &rest[start + 4..];
		match after.find(':') {
			Some(end) => {
				let icon = &after[..end];
				out.push_str(&icon_text(icon));
				rest = &after[end + 1..];
			}
			None => {
				out.push_str(&rest[start..]);
				rest = "";
			}
		}
	}
	out.push_str(rest);
	out.trim().to_string()
}

fn icon_text(icon: &str) -> String {
	if icon == "might" {
		"Might".into()
	} else if icon == "exhaust" {
		"Exhaust".into()
	} else if let Some(amount) = icon.strip_prefix("energy_") {
		format!("{{{amount}}}")
	} else if let Some(rune) = icon.strip_prefix("rune_") {
		let mut rune = rune.to_string();
		if let Some(first) = rune.get_mut(..1) {
			first.make_ascii_uppercase();
		}
		format!("[{rune}]")
	} else {
		format!("[{icon}]")
	}
}

/// The card types the engine has.
const CARD_TYPES: [&str; 6] = ["Unit", "Spell", "Gear", "Legend", "Battlefield", "Rune"];

impl CardEntry {
	/// The engine's id of this card: `rb:ogn-001-298`.
	pub fn card_id(&self) -> CardId {
		CardId::new(format!("rb:{}", self.id))
	}

	/// Equipment details: its Might bonus and the effect text the attached unit gains.
	pub fn equipment(&self) -> Option<(u32, String)> {
		let equipment = self.equipment.as_ref()?;
		let effect = equipment
			.text
			.as_deref()
			.map(clean_text)
			.unwrap_or_default();
		(self.card_type == "Gear" && (equipment.might > 0 || !effect.is_empty()))
			.then_some((equipment.might, effect))
	}

	/// The printed text as shown to players, with an "Attached: ..." line for Equipment.
	pub fn printed_text(&self) -> Option<String> {
		let mut text = self.text.as_deref().map(clean_text).unwrap_or_default();
		if let Some((bonus, effect)) = self.equipment() {
			let mut attached = String::from("Attached:");
			if bonus > 0 {
				attached.push_str(&format!(" +{bonus} Might."));
			}
			if !effect.is_empty() {
				attached.push(' ');
				attached.push_str(&effect.replace('\n', " "));
			}
			text = if text.is_empty() {
				attached
			} else {
				format!("{text}\n{attached}")
			};
		}
		(!text.is_empty()).then_some(text)
	}
}

/// The cards of the files read so far, one entry per name.
#[derive(Debug, Default)]
pub struct Printings {
	pub cards: BTreeMap<CardId, CardEntry>,
	/// Normalized name → card id.
	pub by_name: BTreeMap<String, CardId>,
}

impl Printings {
	/// Adds set files (each a YAML list of cards); a name already known is kept.
	pub fn add_sets<'a>(&mut self, files: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
		for (index, file) in files.into_iter().enumerate() {
			let cards: Vec<CardEntry> = serde_norway::from_str(file)
				.map_err(|error| format!("card file {}: {error}", index + 1))?;
			for card in cards {
				if !CARD_TYPES.contains(&card.card_type.as_str()) {
					continue;
				}
				let key = normalize_name(&card.name);
				if self.by_name.contains_key(&key) {
					continue;
				}
				let id = card.card_id();
				self.by_name.insert(key, id.clone());
				self.cards.insert(id, card);
			}
		}
		Ok(())
	}

	/// Reads the set files of `dir` (`ogn.yaml`, …), the main sets in release order.
	pub fn load_dir(dir: &Path) -> Result<Printings, String> {
		let mut files = Vec::new();
		for set in MAIN_SETS {
			let path = dir.join(format!("{}.yaml", set.to_ascii_lowercase()));
			if path.is_file() {
				files.push(
					std::fs::read_to_string(&path)
						.map_err(|error| format!("{}: {error}", path.display()))?,
				);
			}
		}
		let mut printings = Printings::default();
		printings.add_sets(files.iter().map(String::as_str))?;
		if printings.by_name.is_empty() {
			return Err(format!("no card data (ogn.yaml, …) in {}", dir.display()));
		}
		Ok(printings)
	}

	/// Printed text by card id, for the cards that have some.
	pub fn texts(&self) -> BTreeMap<CardId, String> {
		self.cards
			.iter()
			.filter_map(|(id, card)| Some((id.clone(), card.printed_text()?)))
			.collect()
	}
}

/// This library's name and version, for a page or a report that lists what a program is
/// built from.
pub const fn version_info() -> (&'static str, &'static str) {
	(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn cleans_icons_and_markup() {
		assert_eq!(
			clean_text("<p>:rb_energy_2:, :rb_exhaust:: +1 :rb_might: &amp; more<br />Next</p>"),
			"{2}, Exhaust: +1 Might & more\nNext"
		);
	}

	#[test]
	fn equipment_text_is_shown_as_attached() {
		let mut printings = Printings::default();
		printings
			.add_sets([r#"
- id: ogn-9
  name: Long Sword
  type: Gear
  domains: [Fury]
  energy: 1
  text: "[Equip] :rb_energy_1:"
  equipment:
    might: 2
- id: sfd-9
  name: Long Sword
  type: Gear
"#])
			.unwrap();
		assert_eq!(printings.cards.len(), 1);
		let texts = printings.texts();
		assert_eq!(
			texts.get(&CardId::new("rb:ogn-9")).map(String::as_str),
			Some("[Equip] {1}\nAttached: +2 Might.")
		);
	}
}
