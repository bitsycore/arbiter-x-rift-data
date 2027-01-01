r"""Card text the recognizer can't read yet, ranked by how many decks (official and meta) use the card.

Picks the next feature: the largest group of unread lines that real decks need.

Usage:
	python3 ax.py rift unread [N] [--unread FILE]

	N              how many lines to show (default 60)
	--unread FILE  the recognizer's UNPARSED lines, written by `arbiter-x-kernel-rift-cli pack unread
	               --out FILE` (without it, that command is run now)

Runs from any directory: the packs are found from this file's place in the repository.
Output columns: decks using the card, unread lines on that card, card type, the line.
"""
import collections
import re
import sys

from packs import META, OFFICIAL, PACKS, deck_files, pack_cards, unread_lines


def deck_use():
	"""Lower-case card name -> the deck lists that play it."""
	vUse = collections.Counter()
	for vFile in deck_files([OFFICIAL, META]):
		vSeen = set()
		for vLine in open(vFile, encoding="utf-8"):
			vMatch = re.match(r"\d+ (.+)", vLine.strip())
			if vMatch:
				vSeen.add(vMatch.group(1).strip().lower())
		for vName in vSeen:
			vUse[vName] += 1
	return vUse


def main():
	vMost = 60
	vFile = None
	vArgs = sys.argv[1:]
	vIndex = 0
	while vIndex < len(vArgs):
		vArg = vArgs[vIndex]
		if vArg == "--unread" and vIndex + 1 < len(vArgs):
			vFile = vArgs[vIndex + 1]
			vIndex += 1
		elif vArg.isdigit():
			vMost = int(vArg)
		else:
			sys.exit(f"unread: unknown argument '{vArg}' (usage: -h)")
		vIndex += 1
	vNames = {vCard["id"].removeprefix("rb:"): vCard["name"] for vCard in pack_cards(PACKS)}
	vUse = deck_use()
	vRows = []
	vPerCard = collections.Counter()
	for vLine in unread_lines(vFile):
		vParts = vLine.split("\t")
		if len(vParts) < 4:
			continue
		vPerCard[vParts[1]] += 1
		vRows.append((vUse.get(vNames.get(vParts[1], "").lower(), 0), vParts[1], vParts[2], vParts[3]))
	vRows.sort(key=lambda vRow: -vRow[0])
	for vDecks, vId, vKind, vText in vRows[:vMost]:
		# decks, unread lines on that card, type, text
		print(f"{vDecks:2} {vPerCard[vId]} {vKind[:5]:5} {vText[:170]}")
	if not vRows:
		print("no unread line: the recognizer reads every card")


if __name__ == "__main__":
	main()
