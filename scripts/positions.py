"""The positions real cards are laid out in and played by the table's tests (`positions/*.json` here).

A card is named by its id there, the printing key of the card list: alone where a card is
expected ("hand": ["ogn-003-298"]), in braces inside words ("Play {ogn-003-298}"). A name can
change or be shared by several printings; an id cannot.

Usage:
	python3 ax.py rift positions show WORD ...
		the positions of the cards with one of these ids, or a name that holds the word, with the
		names in place of the ids
	python3 ax.py rift positions ids FILE ...
		writes the ids in place of the card names of these files: a position is easier to write
		with names. In words, a name of one word is only taken for a card the position holds.
"""
import glob
import json
import os
import re
import sys

from packs import CARDS

POSITIONS = os.path.join(os.path.dirname(CARDS), "positions")
ID = r"[a-z]{3}-[a-z]*[0-9]+[a-z]*(?:-[0-9]+)?"
# The fields of a seat that hold cards, one or a list.
SEAT_CARDS = ("legend", "champion", "extra_legends", "battlefield", "hand", "base", "trash", "deck", "at_first", "at_second")
# The fields of a position that hold words.
WORDS = ("steps", "log", "asks", "never", "shows")


def card_names():
	"""The name of every card of the card list, by id."""
	vNames = {}
	for vPath in sorted(glob.glob(os.path.join(CARDS, "*.yaml"))):
		with open(vPath, encoding="utf-8") as vFile:
			vId = None
			for vLine in vFile:
				if vLine.startswith("- id: "):
					vId = vLine[6:].strip()
				elif vLine.startswith("  name: "):
					vName = vLine[8:].strip()
					if vName[:1] == '"':
						vName = json.loads(vName)
					elif vName[:1] == "'":
						vName = vName[1:-1].replace("''", "'")
					vNames[vId] = vName
	return vNames


def read(path):
	with open(path, encoding="utf-8") as vFile:
		return json.load(vFile)


def written(positions):
	"""The text of a file of positions: a field a line."""
	def field(key, value):
		return f"\t\t{json.dumps(key)}: {json.dumps(value, ensure_ascii=False)}"

	vTexts = ["\t{\n" + ",\n".join(field(*vField) for vField in vPosition.items()) + "\n\t}" for vPosition in positions]
	return "[\n" + ",\n".join(vTexts) + "\n]\n"


def changed(position, card, words):
	"""The position with `card` applied to each card it names and `words` to each text."""
	def each(value, change):
		return [change(vOne) for vOne in value] if isinstance(value, list) else change(value)

	vNew = {}
	for vKey, vValue in position.items():
		if vKey == "card":
			vValue = card(vValue)
		elif vKey in ("me", "them"):
			vValue = {vPart: each(vHeld, card) if vPart in SEAT_CARDS else vHeld for vPart, vHeld in vValue.items()}
		elif vKey == "might":
			vValue = {card(vCard): vMight for vCard, vMight in vValue.items()}
		elif vKey == "name" or vKey in WORDS:
			vValue = each(vValue, words)
		vNew[vKey] = vValue
	return vNew


def held(position):
	"""Every card the position names where a card is expected."""
	vHeld = []
	changed(position, lambda vCard: vHeld.append(vCard) or vCard, lambda vText: vText)
	return vHeld


def with_ids(position, ids):
	"""The position with ids for names (`ids`: id by name). A card no name matches is left as it is."""
	vHere = {vCard for vCard in held(position) if vCard in ids}
	vNames = sorted((vName for vName in ids if " " in vName or vName in vHere), key=len, reverse=True)
	vPattern = re.compile(r"(?<![\w{])(?:" + "|".join(map(re.escape, vNames)) + r")(?!\w)")
	return changed(position, lambda vCard: ids.get(vCard, vCard),
		lambda vText: vPattern.sub(lambda vFound: "{" + ids[vFound.group()] + "}", vText))


def with_names(position, names):
	"""The position with names for ids."""
	return changed(position, lambda vCard: names.get(vCard, vCard),
		lambda vText: re.sub(r"\{(" + ID + r")\}", lambda vFound: names.get(vFound.group(1), vFound.group()), vText))


def show(words):
	vNames = card_names()
	for vPath in sorted(glob.glob(os.path.join(POSITIONS, "*.json"))):
		vFound = [with_names(vPosition, vNames) for vPosition in read(vPath)
			if any(vWord == vPosition["card"] or vWord.lower() in vNames.get(vPosition["card"], "").lower() for vWord in words)]
		if vFound:
			print(f"{os.path.basename(vPath)}:\n{written(vFound)}", end="")


def ids(paths):
	vIds = {vName: vId for vId, vName in card_names().items()}
	for vPath in paths:
		vText = written([with_ids(vPosition, vIds) for vPosition in read(vPath)])
		with open(vPath, "w", encoding="utf-8", newline="\n") as vFile:
			vFile.write(vText)
		print(f"wrote {vPath}")


COMMANDS = {"show": show, "ids": ids}

if __name__ == "__main__":
	if len(sys.argv) < 3 or sys.argv[1] not in COMMANDS:
		print(__doc__)
		sys.exit(2)
	COMMANDS[sys.argv[1]](sys.argv[2:])
