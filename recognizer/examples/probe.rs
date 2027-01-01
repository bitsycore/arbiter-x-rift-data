//! Reads card lines and prints what the recognizer makes of each, for trying a wording.
//!
//! ```text
//! cargo run -p arbiter-x-kernel-rift-recognizer --example probe -- FILE    (in games/riftbound)
//! ```
//!
//! Each line of FILE is `Type|text` (`Unit|When you play me, draw 1.`); `\n` in the text
//! separates the card's lines. Unread lines are printed first (`UNPARSED`).

fn main() {
	let path = std::env::args()
		.nth(1)
		.expect("a file of `Type|text` lines");
	let lines = std::fs::read_to_string(path).expect("read the file");
	for (index, line) in lines.lines().enumerate() {
		let Some((kind, text)) = line.split_once('|') else {
			continue;
		};
		let text = text.replace("\\n", "\n");
		let entry = format!(
			"- id: prb-{index:03}-999\n  name: Probe {index}\n  type: {kind}\n  domains: [Fury]\n  energy: 2\n  might: 2\n  rarity: Common\n  text: {}\n",
			serde_json::to_string(&text).expect("text")
		);
		println!("== {kind}: {text}");
		match arbiter_x_kernel_rift_recognizer::import_sets([entry.as_str()]) {
			Ok(library) => {
				for unread in arbiter_x_kernel_rift_recognizer::unread_lines() {
					println!("{unread}");
				}
				for def in library.pool.iter() {
					let mut value = serde_json::to_value(def).expect("json");
					if let Some(fields) = value.as_object_mut() {
						for skip in [
							"id",
							"name",
							"card_type",
							"domains",
							"energy_cost",
							"might",
							"text",
						] {
							fields.remove(skip);
						}
					}
					println!("{value}");
				}
			}
			Err(error) => println!("error: {error}"),
		}
	}
}
