"""Tests of the card data's scripts: deck lists checked, positions read, the status list. The
cards here are made up: no test reads the card list.

	python3 -m unittest discover -s games/riftbound/data/scripts/tests

`ax.py verify` runs them.
"""

import collections
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import decks  # noqa: E402
import positions  # noqa: E402
import status  # noqa: E402

CARDS = {decks.normal(c["name"]): c for c in [
	{"name": "Mira, Tide Caller", "type": "Legend", "domains": ["Calm", "Mind"]},
	{"name": "Mira, Storm Singer", "type": "Unit", "supertype": "Champion", "domains": ["Calm"]},
	{"name": "Harbor Guard", "type": "Unit", "domains": ["Calm"]},
	{"name": "Low Tide", "type": "Spell", "domains": ["Mind"]},
	{"name": "Ember Fox", "type": "Unit", "domains": ["Fury"]},
	{"name": "Quiet Cove", "type": "Battlefield", "domains": []},
	{"name": "Grey Reef", "type": "Battlefield", "domains": []},
	{"name": "Old Pier", "type": "Battlefield", "domains": []},
	{"name": "Calm Rune", "type": "Rune", "domains": ["Calm"]},
	{"name": "Mind Rune", "type": "Rune", "domains": ["Mind"]},
] + [{"name": f"Filler {n}", "type": "Unit", "domains": ["Calm"]} for n in range(13)]}


def deck(main=None, runes="7 Calm Rune\n5 Mind Rune\n", extra=""):
	vMain = main if main is not None else "".join(f"3 Filler {n}\n" for n in range(13))
	return ("Legend:\n1 Mira, Tide Caller\n\nChampion:\n1 Mira, Storm Singer\n\n"
		f"MainDeck:\n{vMain}\nBattlefields:\n1 Quiet Cove\n1 Grey Reef\n1 Old Pier\n\n"
		f"Runes:\n{runes}{extra}")


class Decks(unittest.TestCase):
	def problems(self, text, banned=()):
		with tempfile.TemporaryDirectory() as vTemp:
			vPath = Path(vTemp) / "deck.txt"
			vPath.write_text(text, encoding="utf-8")
			return decks.check(CARDS, str(vPath), {decks.normal(n) for n in banned})

	def test_a_name_loses_its_printing_code_and_its_case(self):
		self.assertEqual(decks.normal("Mira,  Tide Caller (ABC-139/246)"), "mira, tide caller")
		self.assertEqual(decks.normal("Fisher’s Luck"), "fisher's luck")

	def test_a_list_is_read_by_section(self):
		with tempfile.TemporaryDirectory() as vTemp:
			vPath = Path(vTemp) / "deck.txt"
			vPath.write_text("# a note\nLegend:\n1 Mira, Tide Caller\n\nRunes:\n7 Calm Rune\n", encoding="utf-8")
			self.assertEqual(decks.parse(str(vPath)),
				{"legend:": [(1, "Mira, Tide Caller")], "runes:": [(7, "Calm Rune")]})

	def test_a_legal_deck_has_no_problem(self):
		self.assertEqual(self.plain(), [])

	def plain(self, **parts):
		return self.problems(self.sections(deck(**parts)))

	def sections(self, text):
		"""A list with the section names the checker reads (no colon)."""
		vText = text
		for vOld, vNew in (("Legend:", "Legend"), ("Champion:", "Champion"), ("MainDeck:", "Main Deck"),
				("Battlefields:", "Battlefields"), ("Runes:", "Runes"), ("Sideboard:", "Sideboard")):
			vText = vText.replace(vOld, vNew)
		return vText

	def test_a_card_is_given_by_its_id_too(self):
		vCards = {vKey: dict(vCard) for vKey, vCard in CARDS.items()}
		vCards["filler 0"]["id"] = "abc-007-100"
		vMain = "2 abc-007-100\n1 ABC-007/100\n" + "".join(f"3 Filler {n}\n" for n in range(1, 13))
		with tempfile.TemporaryDirectory() as vTemp:
			vPath = Path(vTemp) / "deck.txt"
			vPath.write_text(self.sections(deck(main=vMain)), encoding="utf-8")
			self.assertEqual(decks.check(vCards, str(vPath), set()), [])
			# Its copies count with those given by name.
			vPath.write_text(self.sections(deck(main=vMain + "1 Filler 0\n")), encoding="utf-8")
			self.assertEqual(decks.check(vCards, str(vPath), set()), ["4 copies of filler 0"])

	def test_eleven_runes_are_one_short(self):
		self.assertEqual(self.plain(runes="6 Calm Rune\n5 Mind Rune\n"), ["11 runes, needs 12"])

	def test_a_fourth_copy_and_a_short_deck_are_named(self):
		vMain = "4 Filler 0\n" + "".join(f"3 Filler {n}\n" for n in range(1, 12))
		self.assertEqual(self.plain(main=vMain),
			["4 copies of filler 0", "main deck + champion = 38, needs 40"])

	def test_a_card_outside_the_domains_is_named(self):
		vMain = "".join(f"3 Filler {n}\n" for n in range(13)) + "1 Ember Fox\n"
		self.assertEqual(self.plain(main=vMain), ["Ember Fox is outside the legend's domains (Fury)"])

	def test_a_sideboard_holds_ten_cards(self):
		vSide = "\nSideboard:\n" + "".join(f"1 Filler {n}\n" for n in range(11))
		self.assertIn("sideboard of 11 cards, at most 10", self.plain(extra=vSide))

	def test_an_unknown_card_is_named(self):
		vMain = "".join(f"3 Filler {n}\n" for n in range(13)) + "1 Nobody Home\n"
		self.assertEqual(self.plain(main=vMain), ["unknown card: Nobody Home"])


	def test_a_banned_card_is_named(self):
		self.assertEqual(self.problems(self.sections(deck()), banned=["Filler 3"]), ["Filler 3 is banned"])

	def test_the_ban_list_is_the_card_packs(self):
		with tempfile.TemporaryDirectory() as vTemp:
			vList = Path(vTemp) / "standard.txt"
			vList.write_text("# a note\n- Filler 3\n", encoding="utf-8")
			self.assertEqual(decks.banned_names(str(vList)), {"filler 3"})
		self.assertTrue(decks.banned_names())


class Positions(unittest.TestCase):
	NAMES = {"abc-001-100": "Ember Fox", "abc-002-100": "Bolt", "abc-t01": "Ember Fox Den"}
	IDS = {vName: vId for vId, vName in NAMES.items()}

	def position(self):
		return {"card": "Ember Fox", "me": {"hand": ["Ember Fox", "Bolt"], "legend": "Nobody", "runes": 3},
			"steps": ["Play Ember Fox", "Pay {1}", "Bolt → Ember Fox Den"], "might": {"Ember Fox": 2}}

	def test_names_become_ids_and_come_back(self):
		vIds = positions.with_ids(self.position(), self.IDS)
		self.assertEqual(vIds, {"card": "abc-001-100",
			"me": {"hand": ["abc-001-100", "abc-002-100"], "legend": "Nobody", "runes": 3},
			"steps": ["Play {abc-001-100}", "Pay {1}", "{abc-002-100} → {abc-t01}"], "might": {"abc-001-100": 2}})
		self.assertEqual(positions.with_ids(vIds, self.IDS), vIds, "ids stay as they are")
		self.assertEqual(positions.with_names(vIds, self.NAMES), self.position())

	def test_a_name_of_one_word_needs_its_card_there(self):
		vPosition = {"card": "Ember Fox", "log": ["Bolt the door"]}
		self.assertEqual(positions.with_ids(vPosition, self.IDS)["log"], ["Bolt the door"])


class Status(unittest.TestCase):
	CARDS = [
		{"id": "rb:ogn-010-298", "name": "Bolt", "set": "ogn", "type": "spell", "status": "implemented"},
		{"id": "rb:ogn-t01", "name": "Imp", "set": "ogn", "type": "unit", "status": "implemented"},
		{"id": "rb:ogn-002-298", "name": "Ember Fox", "set": "ogn", "type": "unit", "status": "partial"},
		{"id": "rb:new-001-100", "name": "Harbor Guard", "set": "new", "type": "unit", "status": "implemented"},
	]

	def test_cards_are_listed_by_set_and_number(self):
		vText = status.text(self.CARDS, collections.Counter({"ogn-010-298": 2}))
		self.assertIn("3 of 4 implemented; 1 with a position.", vText)
		vRows = [vLine for vLine in vText.splitlines() if vLine.startswith(("| ogn-", "| new-", "## "))]
		self.assertEqual(vRows, ["## Origins (3)", "| ogn-002-298 | Ember Fox | Unit | partial |  |",
			"| ogn-010-298 | Bolt | Spell | yes | 2 |", "| ogn-t01 | Imp | Unit | yes |  |",
			"## NEW (1)", "| new-001-100 | Harbor Guard | Unit | yes |  |"])

	def test_a_list_says_what_was_implemented(self):
		vText = status.text(self.CARDS, collections.Counter())
		self.assertEqual(status.implemented(vText), {"ogn-010-298": "Bolt", "ogn-t01": "Imp", "new-001-100": "Harbor Guard"})


if __name__ == "__main__":
	unittest.main()
