"""Deck lists and card coverage of the Riftbound packs: one command per report.

Usage (from the repository root; defaults in brackets):
	python3 ax.py rift decks check [CARDS_DIR] DECK.txt|DIR ...
		each deck list against the card list (no pack build needed): 1 legend, 1 champion unit
		of the legend's champion, main deck + champion = 40 or more, at most 3 copies of a name
		(champion counted), at most 3 signature cards of the legend's champion, 12 runes, 3
		battlefields, extra legends only with a card that asks for them (at most 3, of
		different names), a sideboard of 10 cards at most (its copies and signature cards
		counted with the main deck's), every card in the legend's domains (or
		Colorless), every name or id found, and no card of the card pack's ban list (`bans/standard.txt`)
		but in an official starter deck. Exit code 1 if any deck has a problem.
		[games/riftbound/data/cards]
	python3 ax.py rift decks coverage [PACKS] [DECKS ...]
		per set and per type, how many cards are implemented, partial and missing; then for
		the deck lists the share of non-rune copies implemented, the decks closest to complete
		and the cards keeping the most decks from complete. [games/riftbound/data/packs]
	python3 ax.py rift decks starters [PACKS] [DECKS]
		what keeps each official starter deck from complete: the cards not implemented (p:
		partial, m: missing, ?: not in the pack), runes left out.
		[games/riftbound/data/packs games/riftbound/data/packs/riftbound-starter.decks]
"""
import collections
import glob
import os
import re
import sys

from packs import CARDS, OFFICIAL, PACKS, deck_files, deck_name, pack_cards

BANNED = os.path.join(PACKS, "riftbound.cards", "bans", "standard.txt")


# ==================
# MARK: Names
# ==================

def by_id(cards):
	"""The cards' names by id, for the lines of a list that give one."""
	return {vCard["id"].removeprefix("rb:"): vCard["name"] for vCard in cards.values() if "id" in vCard}


def named(name, names):
	"""A deck line's card by name: the one of its id when it gives one, as a pack writes it or as
	it is printed ("ogn-003-298", "OGN-003/298"), with `names` of `by_id`."""
	return names.get(name.strip().lower().replace("/", "-").removeprefix("rb:"), name)


def list_name(name):
	"""A deck line's card name, lower case: "Abandon (UNL-131/219)" loses its printing."""
	return re.sub(r"\s*\([A-Z]+-\d+[a-z]?/\d+\)$", "", name.strip()).lower()


# ==================
# MARK: starters
# ==================

def starters(args):
	vCards = {vCard["name"].lower(): vCard for vCard in pack_cards(args[0] if args else PACKS)}
	vNames = by_id(vCards)
	vDecks = args[1] if len(args) > 1 else OFFICIAL
	for vFile in deck_files([vDecks]):
		vText = open(vFile, encoding="utf-8").read()
		vProduct = re.search(r"# event or product: (.*)", vText)
		vMissing = set()
		for vLine in vText.splitlines():
			vMatch = re.match(r"(\d+) (.+)", vLine)
			if not vMatch:
				continue
			vName = named(vMatch.group(2), vNames).strip()
			vState = vCards.get(vName.lower(), {}).get("status", "?")
			if vState != "implemented" and not vName.lower().endswith(" rune"):
				vMissing.add(f"{vName} ({vState[0]})")
		vDeck = os.path.basename(os.path.dirname(vFile))
		print(f"{vDeck:36} {len(vMissing):2}  {vProduct.group(1)[:50] if vProduct else ''}")
		for vCard in sorted(vMissing):
			print("      " + vCard)


# ==================
# MARK: coverage
# ==================

def coverage(args):
	vCards = {vCard["name"].lower(): vCard for vCard in pack_cards(args[0] if args else PACKS)}

	def row(label, counts):
		vTotal = sum(counts.values())
		print(
			f"{label:12} {vTotal:6} {counts['implemented']:6} {counts['partial']:6}"
			f" {counts['missing']:6} {100 * counts['implemented'] / vTotal:8.1f}%"
		)

	vBySet = collections.defaultdict(collections.Counter)
	vByType = collections.defaultdict(collections.Counter)
	for vCard in vCards.values():
		vBySet[vCard["set"]][vCard["status"]] += 1
		vByType[vCard.get("type")][vCard["status"]] += 1
	print(f"{'':12} {'cards':>6} {'impl':>6} {'part':>6} {'miss':>6} {'complete':>9}")
	for vSet in sorted(vBySet):
		row(vSet, vBySet[vSet])
	print()
	for vType in sorted(vByType, key=str):
		row(str(vType), vByType[vType])
	row("all", collections.Counter(vCard["status"] for vCard in vCards.values()))
	if len(args) < 2:
		return

	vNames = by_id(vCards)
	vCopies = collections.Counter()
	vDecks = []
	vBlockers = collections.Counter()
	vUnknown = set()
	for vFile in deck_files(args[1:]):
		vCounts = collections.Counter()
		vOpen = set()
		for vLine in open(vFile, encoding="utf-8"):
			vMatch = re.match(r"(\d+) (.+)", vLine.strip())
			if not vMatch:
				continue
			vName = list_name(named(vMatch.group(2), vNames))
			vCard = vCards.get(vName)
			if vCard is None:
				vUnknown.add(vName)
				continue
			if vCard.get("type") == "rune":
				continue
			vCounts[vCard["status"]] += int(vMatch.group(1))
			if vCard["status"] != "implemented":
				vOpen.add(vName)
		vCopies += vCounts
		vBlockers.update(vOpen)
		vDecks.append((len(vOpen), deck_name(vFile)))

	vTotal = sum(vCopies.values())
	print()
	print(f"{len(vDecks)} decks, {sum(1 for vOpen, _ in vDecks if vOpen == 0)} complete")
	print(
		f"non-rune card copies: {vTotal}, implemented {vCopies['implemented']}"
		f" ({100 * vCopies['implemented'] / vTotal:.1f}%), partial {vCopies['partial']},"
		f" missing {vCopies['missing']}"
	)
	print("closest incomplete decks (cards not complete):")
	for vOpen, vDeck in sorted(vDeck for vDeck in vDecks if vDeck[0] > 0)[:10]:
		print(f"  {vOpen:3}  {vDeck}")
	print("cards keeping the most decks from complete:")
	for vName, vCount in vBlockers.most_common(15):
		print(f"  {vCount:3}  {vName}")
	if vUnknown:
		print("names not in the pack:", ", ".join(sorted(vUnknown)))


# ==================
# MARK: check
# ==================

def normal(name):
	"""A name to compare: "Akali, Rogue Assassin (VEN-139/246)" loses its printing code."""
	vName = re.sub(r"\s*\([A-Z]{2,4}-\d+[a-z]?/\d+\)\s*$", "", name)
	return re.sub(r"\s+", " ", vName.replace("’", "'")).strip().lower()


def load_cards(folder):
	import yaml

	vCards = {}
	for vPath in sorted(glob.glob(os.path.join(folder, "*.yaml"))):
		with open(vPath, encoding="utf-8") as vFile:
			for vCard in yaml.safe_load(vFile) or []:
				vCards.setdefault(normal(vCard["name"]), vCard)
	return vCards


def parse(path):
	vSections = {}
	vSection = None
	with open(path, encoding="utf-8") as vFile:
		for vLine in vFile:
			vLine = vLine.strip()
			if not vLine or vLine.startswith("#"):
				continue
			vMatch = re.match(r"^(\d+)\s+(.+)$", vLine)
			if vMatch and vSection:
				vSections.setdefault(vSection, []).append((int(vMatch.group(1)), vMatch.group(2)))
			else:
				vSection = vLine.lower()
	return vSections


def banned_names(path=BANNED):
	"""The names the ban list at `path` holds, as `normal` writes them."""
	with open(path, encoding="utf-8") as vFile:
		return {normal(vLine[2:]) for vLine in vFile if vLine.startswith("- ")}


def check(cards, path, banned):
	"""What is wrong with the deck list `path`, one sentence each; nothing when it is legal."""
	vProblems = []
	vNames = by_id(cards)
	vSections = {vSection: [(vCount, named(vName, vNames)) for vCount, vName in vLines]
		for vSection, vLines in parse(path).items()}

	def find(name):
		vCard = cards.get(normal(name))
		if vCard is None:
			vProblems.append(f'unknown card: {name}')
		return vCard

	vLegendEntries = vSections.get('legend', [])
	if sum(vCount for vCount, _ in vLegendEntries) != 1:
		vProblems.append('needs exactly 1 legend')
		return vProblems
	vLegend = find(vLegendEntries[0][1])
	if vLegend is None:
		return vProblems
	if vLegend.get('type') != 'Legend':
		vProblems.append(f'{vLegend["name"]} is not a legend')
	vDomains = set(vLegend.get('domains', []))
	vChampionName = vLegend['name'].split(',')[0].strip().lower()

	vChampionEntries = vSections.get('champion', [])
	if sum(vCount for vCount, _ in vChampionEntries) != 1:
		vProblems.append('needs exactly 1 champion')
	vCopies = {}
	vMainTotal = 0
	for vCount, vName in vChampionEntries:
		vCard = find(vName)
		if vCard:
			if vCard.get('type') != 'Unit' or vCard.get('supertype') != 'Champion':
				vProblems.append(f'{vName} is not a champion unit')
			elif not vCard['name'].lower().startswith(vChampionName):
				vProblems.append(f'{vName} is not a {vChampionName} champion')
		vCopies[normal(vName)] = vCopies.get(normal(vName), 0) + vCount
		vMainTotal += vCount
	vSignatures = 0
	for vCount, vName in vSections.get('main deck', []):
		vCard = find(vName)
		if vCard and vCard.get('type') in ('Rune', 'Battlefield', 'Legend'):
			vProblems.append(f'{vName} cannot be in the main deck')
		if vCard and vCard.get('supertype') == 'Signature':
			vSignatures += vCount
			if vChampionName not in {vTag.lower() for vTag in vCard.get('tags', [])}:
				vProblems.append(f'{vName} is a signature card of another champion')
		vCopies[normal(vName)] = vCopies.get(normal(vName), 0) + vCount
		vMainTotal += vCount
	# The sideboard: 10 cards at most, cards the main deck could hold, their copies and
	# signature cards counted with the main deck's.
	vSideTotal = 0
	for vCount, vName in vSections.get('sideboard', []):
		vCard = find(vName)
		if vCard and vCard.get('type') in ('Rune', 'Battlefield', 'Legend'):
			vProblems.append(f'{vName} cannot be in the sideboard')
		if vCard and vCard.get('supertype') == 'Signature':
			vSignatures += vCount
			if vChampionName not in {vTag.lower() for vTag in vCard.get('tags', [])}:
				vProblems.append(f'{vName} is a signature card of another champion')
		vCopies[normal(vName)] = vCopies.get(normal(vName), 0) + vCount
		vSideTotal += vCount
	if vSideTotal > 10:
		vProblems.append(f'sideboard of {vSideTotal} cards, at most 10')
	if vSignatures > 3:
		vProblems.append(f'{vSignatures} signature cards, at most 3')
	if vMainTotal < 40:
		vProblems.append(f'main deck + champion = {vMainTotal}, needs 40')
	vAnyNumber = {normal(vCard['name']) for vCard in cards.values()
		if 'Your deck can have any number of cards named' in (vCard.get('text') or '')}
	for vName, vCount in vCopies.items():
		if vCount > 3 and vName not in vAnyNumber:
			vProblems.append(f'{vCount} copies of {vName}')
	# Extra legends ("If Neeko is in your deck, choose 3 different legends in addition to your
	# starting legend."): at most 3, of different names, only with a card that asks for them.
	vExtraLegends = vSections.get('extra legends', [])
	if vExtraLegends:
		vAsks = any('choose 3 different legends in addition to your starting legend'
			in ((cards.get(normal(vName)) or {}).get('text') or '')
			for _, vName in vChampionEntries + vSections.get('main deck', []))
		if not vAsks:
			vProblems.append('extra legends without a card that uses them')
		if sum(vCount for vCount, _ in vExtraLegends) > 3:
			vProblems.append('more than 3 extra legends')
		vNames = [normal(vLegend['name'])]
		for _, vName in vExtraLegends:
			vCard = find(vName)
			if vCard and vCard.get('type') != 'Legend':
				vProblems.append(f'{vName} is not a legend')
			if vCard and normal(vCard['name']) in vNames:
				vProblems.append(f'the legend {vName} is chosen twice')
			if vCard:
				vNames.append(normal(vCard['name']))
	vBattlefields = vSections.get('battlefields', [])
	if sum(vCount for vCount, _ in vBattlefields) != 3:
		vProblems.append(f'{sum(vCount for vCount, _ in vBattlefields)} battlefields, needs 3')
	vRunes = vSections.get('rune pool', []) or vSections.get('runes', [])
	if sum(vCount for vCount, _ in vRunes) != 12:
		vProblems.append(f'{sum(vCount for vCount, _ in vRunes)} runes, needs 12')
	for vSection in ('champion', 'main deck', 'battlefields', 'rune pool', 'runes', 'sideboard'):
		for _, vName in vSections.get(vSection, []):
			vCard = cards.get(normal(vName))
			if vCard is None:
				continue
			vExtra = set(vCard.get('domains', [])) - vDomains - {'Colorless'}
			if vExtra:
				vProblems.append(f'{vName} is outside the legend\'s domains ({", ".join(sorted(vExtra))})')
			if normal(vName) in banned:
				vProblems.append(f'{vName} is banned')
	return sorted(set(vProblems))


def check_decks(args):
	vArgs = list(args)
	vCardsDir = CARDS
	if vArgs and os.path.isdir(vArgs[0]) and glob.glob(os.path.join(vArgs[0], "*.yaml")) and not glob.glob(os.path.join(vArgs[0], "**", "*.txt"), recursive=True):
		vCardsDir = vArgs.pop(0)
	if not vArgs:
		print(__doc__)
		sys.exit(2)
	vCards = load_cards(vCardsDir)
	vPaths = []
	for vArg in vArgs:
		if os.path.isdir(vArg):
			vPaths.extend(sorted(glob.glob(os.path.join(vArg, "**", "*.txt"), recursive=True)))
		else:
			vPaths.append(vArg)
	vFailed = False
	vBanned = banned_names()
	for vPath in vPaths:
		vOfficial = os.path.basename(vPath) == "beginner.txt"
		vProblems = check(vCards, vPath, set() if vOfficial else vBanned)
		vName = f"{os.path.basename(os.path.dirname(vPath))}--{os.path.basename(vPath)[:-4]}"
		if vProblems:
			vFailed = True
			print(f"FAIL {vName}: " + "; ".join(vProblems))
		else:
			print(f"OK   {vName}")
	sys.exit(1 if vFailed else 0)


COMMANDS = {"check": check_decks, "coverage": coverage, "starters": starters}

if __name__ == "__main__":
	if len(sys.argv) < 2 or sys.argv[1] not in COMMANDS:
		print(__doc__)
		sys.exit(2)
	COMMANDS[sys.argv[1]](sys.argv[2:])
