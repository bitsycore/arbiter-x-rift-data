"""Every card, and what is known of it: docs/CARD_STATUS.md, written from the card pack (is it
implemented) and the table tests' positions (is its effect played and checked). Nothing in it is
kept by hand.

Usage:
	python3 ax.py rift status [--check]
		writes the list, after the card pack is built again or a position is added
	--check  writes nothing: fails when the list is not what the pack and the positions give, and
	         names the cards that were implemented and are not anymore
"""
import collections
import glob
import os
import re
import sys

from catalog import SET_NAMES
from packs import CARDS, PACKS, pack_cards
from positions import POSITIONS, read

STATUS = os.path.join(os.path.dirname(CARDS), "docs", "CARD_STATUS.md")

HEAD = """# Card status

Every card of the pack, one line each. Written by `ax.py rift status` from the card pack and the
positions: do not edit it. `ax.py verify` fails when it is stale, or when a card that was
implemented is not anymore.

- **Implemented**: the engine plays all of the card's text.
- **Positions**: how many positions of `positions/` are about the card: laid out on the
  table, played by clicks, its effect checked. With none, its blocks still have scenarios on test
  cards, and bots play it in thousands of games with the rules checked; every card of the sets up
  to Radiance was also played on the table once and its pictures read against its text
  (2026-12-29).

"""

def order(key):
	"""Cards by number, tokens and reprints (`unl-t01`) last."""
	vNumber = re.fullmatch(r"[a-z]+-(\d+)(.*)", key)
	return (0, int(vNumber.group(1)), vNumber.group(2)) if vNumber else (1, 0, key)

def text(cards, counts):
	"""The list of `cards` ({"id", "name", "set", "type", "status"}), with how many positions each has."""
	vKnown = {vSet.lower(): vName for vSet, vName in SET_NAMES.items()}
	vSets = list(vKnown) + sorted({vCard["set"] for vCard in cards} - set(vKnown))
	vDone = sum(vCard["status"] == "implemented" for vCard in cards)
	vLaid = sum(counts[vCard["id"].removeprefix("rb:")] > 0 for vCard in cards)
	vOut = [HEAD + f"{vDone:,} of {len(cards):,} implemented; {vLaid:,} with a position.\n"]
	for vSet in vSets:
		vRows = sorted((vCard for vCard in cards if vCard["set"] == vSet), key=lambda vCard: order(vCard["id"].removeprefix("rb:")))
		if not vRows:
			continue
		vOut.append(f"\n## {vKnown.get(vSet, vSet.upper())} ({len(vRows)})\n\n"
			"| Number | Card | Type | Implemented | Positions |\n|---|---|---|---|---|\n")
		for vCard in vRows:
			vKey = vCard["id"].removeprefix("rb:")
			vState = "yes" if vCard["status"] == "implemented" else vCard["status"]
			vOut.append(f"| {vKey} | {vCard['name']} | {vCard['type'].capitalize()} | {vState} | {counts[vKey] or ''} |\n")
	return "".join(vOut)

def implemented(listed):
	"""The cards a written list says are implemented: name by id."""
	return dict(re.findall(r"^\| (\S+) \| (.*?) \| \w+ \| yes \|", listed, re.M))

def main(args):
	vCounts = collections.Counter(vPosition["card"]
		for vPath in glob.glob(os.path.join(POSITIONS, "*.json")) for vPosition in read(vPath))
	vNew = text(pack_cards(PACKS), vCounts)
	if "--check" not in args:
		with open(STATUS, "w", encoding="utf-8", newline="\n") as vFile:
			vFile.write(vNew)
		print(f"wrote {STATUS}")
		return
	with open(STATUS, encoding="utf-8") as vFile:
		vOld = vFile.read()
	vNow = implemented(vNew)
	vLost = {vId: vName for vId, vName in implemented(vOld).items() if vId not in vNow}
	for vId, vName in sorted(vLost.items()):
		print(f"lost: {vId}\t{vName}")
	if vLost:
		sys.exit(f"{len(vLost)} cards are not implemented anymore")
	if vNew != vOld:
		sys.exit("data/docs/CARD_STATUS.md is stale: python3 ax.py rift status")
	print(f"{len(vNow)} implemented, none lost")

if __name__ == "__main__":
	main(sys.argv[1:])
