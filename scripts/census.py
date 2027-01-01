r"""Census of every building block in the card text: what the engine needs, ranked by deck use.

Reads the whole card list, splits each card's text into abilities and sentences, strips reminder
text (each keyword's reminder is kept once), normalizes numbers, domains, icons, tags and
self-references, then classifies each piece into block families: keywords, trigger openings,
conditions, effects, targets, costs, durations, replacements and static abilities. For every
block it counts cards, decks (official and meta) and deck copies, and the card pack status of those cards.

A block is "known" when at least one implemented card of the draft pack uses it (its text was
fully read, so the engine can express it). The work on an unfinished card is read from the lines
the recognizer did not read (--unread): each such sentence needs its new blocks or, when all its
blocks are known, the known block implemented cards use the least (a wording or parameter is
missing). The plan then ranks work items by the deck copies they complete, greedily: each round
picks the item that completes the most copies, counting a card that still needs k items as 1/k
of its copies. The groups (GROUPS) are the proposed generic blocks, ranked the same way.

Usage:
	python3 ax.py rift census --unread --md /tmp/census.md

	--unread [F]  the recognizer's UNPARSED lines: those of the file F (written by
	              `arbiter-x-kernel-rift-cli pack unread --out F`), or without F the ones that command
	              finds now (without --unread, every sentence of an unfinished card counts as
	              unread)
	--md OUT      also write the Markdown tables to OUT
	--dump        print every normalized sentence with its blocks (to refine the patterns)
	--unplaced N  print the N most used sentences that no pattern placed (default 0)

Runs from any directory: the inputs are found from this file's place in the repository.
Inputs: games/riftbound/data/cards/*.yaml (text), the card pack's cards/*.yaml (status), the deck
packs' decks/<legend>/*.txt (deck use; names as in ax.py rift decks coverage).
Standard library only: the YAML files are read line by line, like the other scripts here.
"""
import collections
import glob
import json
import os
import re
import sys

from packs import CARDS, META, OFFICIAL, card_files, deck_files, unread_lines

# ==================
# MARK: Vocabulary
# ==================

DOMAINS = ["Fury", "Calm", "Mind", "Body", "Chaos", "Order", "Colorless"]

# Bracketed words that are rules keywords; any other bracketed word is a tag.
KEYWORDS = [
	"Action", "Reaction", "Hidden", "Deflect", "Equip", "Empowered", "Ganking", "Add", "Empower",
	"Equipment", "Accelerate", "Tank", "Deathknell", "Assault", "Temporary", "Deploy", "Shield",
	"Repeat", "Level", "Stun", "Flow", "Ambush", "Buff", "Weaponmaster", "Mighty", "Vision",
	"Legion", "Burn", "Predict", "Hunt", "Show Off", "Quick-Draw", "Disarm", "Backline", "Unique",
]

# Hand verdict per keyword: (kind, why). "sugar": the reminder text is trigger, condition, effect
# or aura blocks the engine already has or needs anyway; "kernel": a rule of the game itself
# (timing, combat, costs, zones, deck building) that no card block can express.
KEYWORD_VERDICTS = {
	"Action": ("kernel", "timing window: playable on your turn or in showdowns"),
	"Reaction": ("kernel", "timing window: playable any time, even on the chain"),
	"Hidden": ("kernel", "a zone action: hide face down for a cost, play later for free"),
	"Deflect": ("kernel", "a cost added to enemy spells and abilities that choose it"),
	"Equip": ("sugar", "an activated ability: pay, attach to a unit you control"),
	"Equipment": ("kernel", "attachment: the unit gains what the gear grants"),
	"Empowered": ("sugar", "a condition (`empowered`) on auras and effects"),
	"Empower": ("sugar", "an activated ability with the effect `empower`"),
	"Ganking": ("kernel", "a movement rule: may move battlefield to battlefield"),
	"Add": ("sugar", "an effect: add resources that last this step"),
	"Accelerate": ("kernel", "an optional additional cost that changes how it enters"),
	"Tank": ("kernel", "combat damage assignment order"),
	"Deathknell": ("sugar", "a trigger: when I die"),
	"Assault": ("sugar", "a conditional aura: +N Might while I'm an attacker"),
	"Shield": ("sugar", "a conditional aura: +N Might while I'm a defender"),
	"Temporary": ("sugar", "a trigger: at the start of your turn, kill me"),
	"Deploy": ("kernel", "a play destination for gear plus a hold trigger"),
	"Repeat": ("kernel", "an optional additional cost that runs the effect again"),
	"Level": ("sugar", "a condition: while you have N XP"),
	"Stun": ("sugar", "give `no-combat-damage` this turn, plus a stunned flag that conditions read"),
	"Flow": ("kernel", "an alternative cost and zone: play from the trash, then banish"),
	"Ambush": ("kernel", "a timing and destination rule: Reaction speed to a battlefield you hold units at"),
	"Buff": ("kernel", "a counter (one per unit) and its Might"),
	"Weaponmaster": ("sugar", "a trigger: when you play me, attach an Equipment (pay its Equip)"),
	"Mighty": ("sugar", "a condition: Might 5 or more"),
	"Vision": ("sugar", "a trigger: when you play me, look at the top card, may recycle it"),
	"Legion": ("sugar", "a condition: you played another card this turn"),
	"Burn": ("sugar", "an effect: the opponent recycles or loses (burn out)"),
	"Predict": ("sugar", "an effect: look at the top N cards, recycle any"),
	"Hunt": ("sugar", "a trigger: when I conquer or hold, gain N XP"),
	"Show Off": ("kernel", "an optional reveal as it is played, read by later conditions"),
	"Quick-Draw": ("sugar", "Reaction speed plus a trigger: attach as it is played"),
	"Disarm": ("sugar", "a trigger: when I attack, an enemy unit here gets -N Might this turn"),
	"Backline": ("kernel", "combat damage assignment: assigned last"),
	"Unique": ("kernel", "deck building and control limit: one copy"),
}

# Block patterns per family: (block, regex) on normalized text. A sentence may match several
# families. Openings: the first match wins. Conditions: the first specific "if-*" wins (the generic
# "if-other" only when none matched); the others all count. Other families: every match counts.
OPENINGS = [
	("when-play-self", r"^when (you play SELF|SELF (is played|enter))"),
	("when-play-self-from-facedown", r"^when you play SELF from face ?down"),
	("when-you-play-card", r"^when(ever)? you play (a|an|your|another|two|N|a card|cards)\b"),
	("when-opponent-plays", r"^when(ever)? an? (opponent|enemy) plays?"),
	("when-attack-or-defend", r"^when(ever)? (SELF|you) (attack|defend)"),
	("when-unit-attacks", r"^when(ever)? (a|an|one or more) (friendly |enemy )?units? (attack|defend)"),
	("when-conquer-or-hold", r"^when(ever)? (SELF|you) (conquer|hold)"),
	("when-conquer-or-hold-other", r"^when(ever)? (a|an) .* (conquers?|holds?)\b"),
	("when-dies-self", r"^when SELF (die|am killed)"),
	("when-dies-other", r"^when(ever)? (a|an|another|one or more|N or more) .*(dies|die)\b"),
	("when-kill", r"^when(ever)? (SELF|you) kills?\b"),
	("when-move", r"^when(ever)? (SELF|a|an|one or more|you) .*\bmoves?\b"),
	("when-take-damage", r"^when(ever)? .*\b(takes?|is dealt|are dealt) damage"),
	("when-deal-damage", r"^when(ever)? .*\bdeals? damage"),
	("when-win-combat", r"^when(ever)? .*\bwins? (a )?combat"),
	("when-discard", r"^when(ever)? .*\bdiscards?\b"),
	("when-draw", r"^when(ever)? .*\bdraws?\b"),
	("when-buff", r"^when(ever)? .*\bbuff"),
	("when-exhaust-or-ready", r"^when(ever)? .*\b(become|becomes) (exhausted|ready)|^when(ever)? .*\bready\b"),
	("when-choose", r"^when(ever)? .*\b(chooses?|targets?)\b"),
	("when-hide", r"^when(ever)? you hide"),
	("when-recycle-or-channel", r"^when(ever)? .*\b(recycle|channel)"),
	("when-score", r"^when(ever)? .*\bscores?\b"),
	("when-equip-or-attach", r"^when(ever)? .*\b(equip|attach)"),
	("when-spend", r"^when(ever)? .*\b(spend|pay)"),
	("when-gain-xp", r"^when(ever)? .*\bgain .*xp"),
	("when-showdown", r"^when(ever)? .*\bshowdown"),
	("when-other", r"^when(ever)?\b"),
	("start-of-turn", r"^at the (start|beginning) of (your|each|each player's|the) (first )?(turn|beginning phase)"),
	("end-of-turn", r"^at the end of (your|each|each player's|the) turn"),
	("start-of-combat-or-showdown", r"^at the (start|beginning) of (each |a )?(combat|showdown)"),
	("first-time-each-turn", r"^the (first|second|third) time\b"),
	("once-each-turn", r"^once each turn\b"),
]

CONDITIONS = [
	("if-you-do", r"\bif you do\b|\bif you did\b"),
	("if-this-kills", r"\bif (this|it) kills\b|\bif .* (dies|is killed) this way"),
	("if-showed-off", r"\bif you showed off\b"),
	("if-paid-additional", r"\bif you paid (the|its|an) additional cost|\bif you spent\b"),
	("if-control-count", r"\bif you control (N|a|an|another|no|exactly|SELF|two|three)\b"),
	("if-alone", r"\bif SELF('m| am| is)? alone|\balone\b"),
	("if-played-this-turn", r"\bif you('ve| have)? played\b|\bif you've\b"),
	("if-died-this-turn", r"\bif .*died this turn"),
	("if-might", r"\bif (SELF|it|that unit|its) .*might\b|\bif .*\[Mighty\]"),
	("if-empowered", r"\bif (SELF|it)('re|'s| is| am)? \[Empowered\]|\[Empowered\] (>|-|:)"),
	("if-opponent-has", r"\bif an? (opponent|enemy)\b"),
	("if-points", r"\bif .*\bpoints?\b"),
	("if-hand-or-trash-count", r"\bif .*\b(hand|trash|main deck)\b"),
	("if-at-battlefield", r"\bif (SELF|it|you)( am|'m|'re| is| are)? (at|in) (a |the )?(battlefield|base|combat|showdown)"),
	("if-tag-or-type", r"\bif (it|that|the chosen|SELF)( unit| card)?('s| is) (a|an)\b"),
	("if-turn", r"\bif it's (your|not your|an opponent's) turn|\bon your turn\b|\bduring your turn\b"),
	("if-other", r"\bif\b"),
	("otherwise", r"\botherwise\b"),
	("unless", r"\bunless\b"),
	("while", r"\bwhile\b|\bas long as\b"),
	("count-expression", r"\bfor each\b|\bequal to the number of\b|\bincreased by (your|the number)\b|\bthat many\b"),
	("value-expression", r"\bequal to (SELF's|its|their|that|the|your|twice)\b|\bas damage\b|\bthat much\b|\bhighest Might\b"),
	("level", r"\[Level N\]"),
	("legion", r"\[Legion\]"),
]

EFFECTS = [
	("deal", r"\bdeals? (N|damage equal|that much|it|damage)\b|\bdeals? N damage\b|\bdeal N\b|\bdeal .* as damage\b"),
	("kill", r"\bkills?\b(?! this,)"),
	("move", r"\bmoves?\b"),
	("swap", r"\bswap\b"),
	("return-to-hand", r"\breturn .* to (its owner's|their owners'|your|its|their) hands?|\bto (its owner's|their owners') hand"),
	("return-from-trash", r"\breturn .* from (your|a) trash|\bplay .* from (your|a) trash"),
	("recall", r"\brecall\b"),
	("draw", r"\bdraws? (N|a card|cards|that many|one|two|it|them|any)\b|\bdraw N\b"),
	("discard", r"\bdiscards? (N|a|that|cards?|any|your hand|one)\b"),
	("recycle", r"\brecycles?\b"),
	("look-at-or-reveal", r"\b(look at|reveal|reveals)\b"),
	("search-deck", r"\b(search|look through)\b|\bfrom (your|their) main deck\b"),
	("banish", r"\bbanish"),
	("buff-counter", r"\bbuff (SELF|it|a|an|another|each|them|up to|that)\b|\bbuffed\b|\[Buff\]|\bspend a buff\b|\bbuff all\b"),
	("might-mod", r"[+-]N Might\b|\bdouble\b.*\bmight\b"),
	("give-keyword", r"\bgive .*\[[A-Z][a-zA-Z -]*\]|\bgains? \[[A-Z][a-zA-Z -]*\]"),
	("stun", r"\[Stun\]|\bstun\b"),
	("ready", r"\bready (a|an|it|them|SELF|up to|each|all|that|N|another|your|two|three)\b"),
	("enters-ready", r"\benters? ready\b"),
	("exhaust", r"(?<!may )\bexhaust (a|an|it|them|up to|each|all|that|N|another)\b"),
	("choose-target", r"^(then,? )?(you may )?choose (a|an|up to|another|N|the|two|one of|a friendly|an enemy)\b(?! —)"),
	("choose-player", r"\bchoose an opponent\b|\bplayers? chooses?\b|\bthey guess\b|\bchoose (cards|runes)\b"),
	("mill-to-trash", r"\binto (your|their) trash\b|\bput .* in(to)? (your|their) trash\b"),
	("might-set", r"\bbase Might becomes\b|\bincrease its Might to\b"),
	("token", r"\bplay (a|an|N|two|three|four|one) .*\btokens?\b|\btoken\b"),
	("play-from-zone", r"\bplay (it|that|them|those|a .* from|an? .* from|.* ignoring)\b(?!.*\btoken)|\byou may play that card\b|\bplay one( of them)?\b|\bplays those cards\b"),
	("counter", r"\bcounter\b"),
	("channel", r"\bchannel"),
	("add-resource", r"\[Add\]"),
	("score", r"\bscores? (N|a) points?\b|\byou score\b|\bscore\b"),
	("burn", r"\[Burn N\]"),
	("predict", r"\[Predict( N)?\]"),
	("gain-xp", r"\bgain N XP\b|\bgains? .*\bXP\b"),
	("hide-or-facedown", r"\bhide\b|\bface ?down\b"),
	("attach-or-equip", r"\battach|\bdetach|\bequip\b"),
	("empower", r"\[Empower\]|\bempower\b|\bdisempower\b"),
	("heal-or-prevent", r"\bheal\b|\bprevent\b"),
	("copy", r"\bcopy\b|\bcopies\b"),
	("take-control", r"\b(gain|take) control\b|\byou control it until\b"),
	("extra-turn", r"\btake (a|an extra) turn\b"),
	("choose-one", r"\bchoose one\b|\bchoose two\b|•|\bbased on\b"),
	("name-choice", r"\bname a\b|^as you play SELF, choose\b"),
	("redirect", r"\bnew choices\b|\bnew targets?\b"),
	("do-times", r"\bdo this N times\b|\bN times\b"),
	("put-on-top-or-bottom", r"\b(top|bottom) of (your|their|its owner's) (main |rune )?deck\b"),
]

TARGETS = [
	("unit", r"\bunits?\b"),
	("gear", r"\bgears?\b"),
	("spell", r"\bspells?\b"),
	("ability", r"\babilit(y|ies)\b"),
	("rune", r"\brunes?\b"),
	("legend", r"\blegends?\b"),
	("battlefield", r"\bbattlefields?\b"),
	("card-in-hand", r"\bfrom (your|their) hand\b|\bin (your|their) hand\b"),
	("card-in-trash", r"\b(in|from) (your|a|their) trash\b"),
	("whose-friendly", r"\bfriendly\b|\byou control\b|\byour\b"),
	("whose-enemy", r"\benemy\b|\bopponent'?s?\b|\ban opponent controls\b"),
	("where-here", r"\bhere\b|\bthere\b|\bSELF's (location|battlefield)\b|\bsame (location|battlefield)\b"),
	("where-base", r"\bbase\b"),
	("where-battlefield", r"\bat a battlefield\b"),
	("other", r"\banother\b|\bother\b"),
	("up-to-n", r"\bup to (N|one|two|three)\b|\bany number of\b"),
	("all-each", r"\b(each|all)\b"),
	("filter-might", r"\bwith N Might or (less|more)\b|\bwith (less|more|the (most|least)|no) Might\b|\b(less|more|greater) Might\b"),
	("filter-cost", r"\b(cost|costs) (N|{N}|less|more)\b|\bwith (an? )?(Energy|Power) cost\b|\bcosts? .* or (less|more)\b"),
	("filter-domain", r"\bDOMAIN (unit|spell|gear|card|rune)s?\b"),
	("filter-tag", r"\bTAG\b"),
	("filter-damaged", r"\bdamaged\b"),
	("filter-exhausted-ready", r"\bexhausted (unit|enemy|friendly)|\bready (unit|enemy|friendly)"),
	("filter-keyword", r"\bwith \[[A-Z]"),
	("filter-token", r"\btoken\b"),
	("filter-champion", r"\bchampion\b"),
	("in-combat", r"\bin (this )?combat\b|\battacking\b|\bdefending\b|\battacker\b|\bdefender\b"),
	("it-reference", r"\b(it|its|them|that unit|that card|that gear|that spell)\b"),
	("self", r"\bSELF\b"),
]

COSTS = [
	("additional-cost", r"\bas an additional cost\b|\badditional cost\b"),
	("cost-reduction", r"(?i)\bcosts? (N|{N}|{C}) less\b|\breduce (SELF's|its|the|my) (Energy )?cost|\bless to play\b|\bcosts? less\b|\bcosts? (is|are) reduced\b"),
	("cost-increase", r"\bcosts? (N|{N}|{C}) more\b|\bmore to play\b|\bincrease .* cost"),
	("ignore-cost", r"\bignor(e|ing) (its|their|SELF's|the|all)? ?(costs?|energy cost|power cost)\b|\bfor free\b|\bwithout paying\b"),
	("pay-optional", r"\byou may pay\b|\bpay (N|{N}|{C}|{A})\b"),
	("exhaust-cost", r"^(.*, )?Exhaust(, .*)?:|^(.*, )?Exhaust:"),
	("activated-ability", r"^[^.]*:\s"),
	("kill-or-discard-cost", r"^(kill|discard|exhaust|recycle|spend|return) [^:]*:"),
	("spend-xp", r"\bspend N XP\b"),
	("power-cost-ref", r"\{C\}|\{A\}"),
	("resource-restriction", r"(?i)\b(Use|Spend) (SELF |only|SELF's )?.*only (to|during)\b|^Use only\b"),
	("ability-restriction", r"^Use SELF ability only\b|^Use only once\b|\bmay use SELF ability once\b"),
]

DURATIONS = [
	("this-turn", r"\bthis turn\b"),
	("until", r"\buntil\b"),
	("next-turn", r"\bnext turn\b|\byour next\b"),
	("permanent", r"\bpermanently\b|\bfor the rest of the game\b"),
]

REPLACEMENTS = [
	("instead", r"\binstead\b"),
	("would", r"\bwould\b"),
	("cant", r"\bcan't\b|\bcannot\b"),
	("must", r"\bmust\b"),
	("prevent", r"\bprevent\b"),
	("dont", r"\bdon't\b|\bdoesn't\b"),
	("also", r"\balso\b|\bas if\b"),
]

STATICS = [
	("self-might-aura", r"^SELF (have|has|get|gets) [+-]N Might|^SELF's Might\b|^SELF Might is\b"),
	("self-keyword-aura", r"^SELF (have|has) \[|^SELF (enter|enters) (ready|exhausted)\b"),
	("group-aura", r"^(other |each |all )?(friendly |enemy |your |other )*(units|gear|legends|tokens|TAGs?|Mechs|DOMAIN units|units here|units there)\b.* (have|has|get|gets|enter)\b"),
	("granted-ability", r"\bhave \"|\bhas \"|\bgain \""),
	("rule-change", r"^(you|players|opponents|each player) (may|can|can't|don't|must)\b|^you can\b|\bany number of (buffs|cards named)\b|^Skip\b|\bpoints needed to win\b"),
	("play-destination", r"(?i)\bplay(ed)? SELF (only )?to\b|\bbe played to\b|\bplayed to (open|any)\b|\bplay SELF only\b"),
	("trigger-doubling", r"\btrigger an additional time\b|\bare also (conquer|hold) effects\b"),
	("tag-grant", r"^SELF am a TAG\b|\bgain that tag\b|\bhave all Exhaust abilities\b"),
	("while-aura", r"^while\b"),
	("battlefield-text", r"\bhere\b.*\b(have|has|can't|enter)\b"),
]

FAMILIES = [
	("opening", OPENINGS),
	("condition", CONDITIONS),
	("effect", EFFECTS),
	("target", TARGETS),
	("cost", COSTS),
	("duration", DURATIONS),
	("replacement", REPLACEMENTS),
	("static", STATICS),
]

# Families that decide whether a sentence is "placed": targets and durations alone do not.
PLACING = {"opening", "condition", "effect", "cost", "replacement", "static", "keyword"}

# ==================
# MARK: Loading
# ==================


def scalar(raw):
	"""A YAML scalar of the card list: double-quoted (JSON escapes), single-quoted or plain."""
	raw = raw.strip()
	if raw.startswith('"'):
		return json.loads(raw)
	if raw.startswith("'"):
		return raw[1:-1].replace("''", "'")
	return raw


def load_cards():
	"""Cards of the card list: dicts with id, name, type, supertype, tags, text (main + equipment)."""
	vCards = []
	for vFile in sorted(glob.glob(os.path.join(CARDS, "*.yaml"))):
		vCard = None
		vInEquipment = False
		for vLine in open(vFile, encoding="utf-8"):
			vLine = vLine.rstrip("\n")
			vMatch = re.match(r"- id: (\S+)", vLine)
			if vMatch:
				vCard = {"id": vMatch.group(1), "set": os.path.basename(vFile)[:-5], "text": [], "tags": []}
				vCards.append(vCard)
				vInEquipment = False
				continue
			if vCard is None:
				continue
			vMatch = re.match(r"  ([a-z_]+):\s*(.*)", vLine)
			if vMatch:
				vKey, vValue = vMatch.groups()
				vInEquipment = vKey == "equipment"
				if vKey in ("name", "type", "supertype"):
					vCard[vKey] = scalar(vValue)
				elif vKey == "tags":
					vCard["tags"] = [scalar(vTag) for vTag in vValue.strip("[]").split(",") if vTag.strip()]
				elif vKey == "text" and vValue:
					vCard["text"].append(("card", scalar(vValue)))
				continue
			vMatch = re.match(r"    text:\s*(.*)", vLine)
			if vMatch and vInEquipment:
				vCard["text"].append(("equipment", scalar(vMatch.group(1))))
	return vCards


def load_status():
	"""Draft pack status by card list id (without the rb: prefix)."""
	vStatus = {}
	for vFile in card_files():
		vId = None
		for vLine in open(vFile, encoding="utf-8"):
			vMatch = re.match(r"- id: rb:(\S+)", vLine)
			if vMatch:
				vId = vMatch.group(1)
				continue
			vMatch = re.match(r"  status: (\S+)", vLine)
			if vMatch and vId:
				vStatus[vId] = vMatch.group(1)
	return vStatus


def load_decks():
	"""Per lower-case card name: (decks using it, copies over all decks); and the deck count."""
	vDecks = collections.Counter()
	vCopies = collections.Counter()
	vFiles = deck_files([OFFICIAL, META])
	for vFile in vFiles:
		vSeen = set()
		for vLine in open(vFile, encoding="utf-8"):
			vMatch = re.match(r"(\d+) (.+)", vLine.strip())
			if not vMatch:
				continue
			vName = re.sub(r"\s*\([A-Z]+-\d+[a-z]?/\d+\)$", "", vMatch.group(2).strip()).lower()
			vCopies[vName] += int(vMatch.group(1))
			vSeen.add(vName)
		vDecks.update(vSeen)
	return vDecks, vCopies, len(vFiles)


# ==================
# MARK: Normalizing
# ==================

ICONS = [
	(r":rb_energy_(\d+):", r"{\1}"),
	(r":rb_rune_rainbow:", "{A}"),
	(r":rb_rune_[a-z]+:", "{C}"),
	(r":rb_might:", "Might"),
	(r":rb_exhaust:", "Exhaust"),
	(r":rb_[a-z_0-9]+:", "{ICON}"),
]


def self_names(card):
	"""Words that name the card itself: its full name and, for champions, the part before the comma."""
	vName = card.get("name", "")
	vNames = [vName]
	if "," in vName:
		vNames.append(vName.split(",")[0])
	return [vPart for vPart in vNames if len(vPart) > 2]


def strip_reminders(text, reminders):
	"""Removes reminder text in parentheses; counts each reminder seen after a keyword (the most
	common one is kept: a parenthesis after two keywords explains both)."""
	for vMatch in re.finditer(r"\[([A-Z][A-Za-z -]*?)( \d+)?\]((?:\[>\]|[^()\[\n>]){0,80}?)\s*\(([^()]*)\)", text):
		vKeyword = vMatch.group(1)
		vShared = re.search(r"\]\s*(,|and|or)?\s*$", text[: vMatch.start()]) is not None
		if vKeyword in KEYWORDS and re.match(r"[A-Z+-]", vMatch.group(4)) and not vShared:
			reminders.setdefault(vKeyword, collections.Counter())[re.sub(r"\b\d+\b", "N", vMatch.group(4).strip())] += 1
	return re.sub(r"\s*\([^()]*\)", "", text)


# Tags of the card list (filled by census()); written plainly in text ("another Mech") they become TAG.
gTags = set()


def normalize(text, card):
	"""Icons, numbers, domains, tags and the card's own name to fixed tokens."""
	vText = text
	for vPattern, vReplace in ICONS:
		vText = re.sub(vPattern, vReplace, vText)
	for vName in self_names(card):
		vText = re.sub(r"\b" + re.escape(vName) + r"\b", "SELF", vText)
	if gTags:
		vAlternatives = "|".join(re.escape(vTag) for vTag in sorted(gTags, key=len, reverse=True))
		vText = re.sub(r"(?<![\w'])(" + vAlternatives + r")('s|s|es)?(?![\w'])", "TAG", vText)
	vText = re.sub(r"\[(" + "|".join(DOMAINS) + r")\]", "DOMAIN", vText)
	vText = re.sub(r"\b(" + "|".join(DOMAINS) + r")\b", "DOMAIN", vText)

	def bracket(match):
		vWord = match.group(1)
		if vWord in KEYWORDS:
			return match.group(0)
		if re.match(r"[a-z]+-t\d+", vWord):
			return "TOKEN"
		return "TAG"

	vText = re.sub(r"\[([A-Za-z][A-Za-z' -]*?|[a-z]+-t\d+)\]", bracket, vText)
	vText = re.sub(r"\b\d+\b", "N", vText)
	vText = re.sub(r"\{\d+\}", "{N}", vText)
	# Self-references: I, me, my, myself, this (card); "this turn" and similar stay.
	vText = re.sub(r"\bI'm\b", "SELF is", vText)
	vText = re.sub(r"\b(I|me|myself)\b", "SELF", vText)
	vText = re.sub(r"\bmy\b", "SELF's", vText)
	vText = re.sub(r"\bMy\b", "SELF's", vText)
	vText = re.sub(r"\b[Tt]his (unit|gear|spell|card|battlefield|legend)\b", "SELF", vText)
	vText = re.sub(r"\b[Tt]his\b(?! (turn|way|combat|game|one|phase|showdown|step))", "SELF", vText)
	vText = re.sub(r"\s+", " ", vText).strip()
	return vText


def sentences(ability):
	"""Splits a normalized ability into sentences and bullet modes."""
	vParts = re.split(r"(?<=[.!])\s+(?=[A-Z\[{•])|\s*•\s*", ability)
	return [vPart.strip() for vPart in vParts if vPart and vPart.strip(" .")]


def clauses(sentence):
	"""Opening and body of a sentence: "When X, Y." -> ("When X", "Y.")."""
	vMatch = re.match(r"^((?:When|Whenever|At the|The first time|The second time|Once each turn)[^,]*?),\s*(.*)$", sentence)
	if vMatch:
		return vMatch.group(1), vMatch.group(2)
	return None, sentence


# ==================
# MARK: Classifying
# ==================


def classify(sentence):
	"""Blocks of one normalized sentence: list of (family, block, variant text)."""
	vHits = []
	vOpening, vBody = clauses(sentence)
	vLow = sentence[0].lower() + sentence[1:] if sentence else sentence
	if vOpening:
		vOpenLow = vOpening[0].lower() + vOpening[1:]
		for vBlock, vPattern in OPENINGS:
			if re.search(vPattern, vOpenLow):
				vHits.append(("opening", vBlock, vOpenLow))
				break
		# "When I attack, if …": the condition belongs to the opening.
	vBodyLow = vBody[0].lower() + vBody[1:] if vBody else vBody
	# Keywords written as an ability line ("[Tank]", "[Assault 2]", "[Deathknell] — …").
	for vMatch in re.finditer(r"\[([A-Z][A-Za-z -]*?)( N)?\]", sentence):
		if vMatch.group(1) in KEYWORDS:
			vHits.append(("keyword", vMatch.group(1), vMatch.group(0)))
	for vFamily, vPatterns in FAMILIES:
		if vFamily == "opening":
			continue
		vSource = vLow if vFamily in ("condition", "cost", "static", "replacement") else vBodyLow
		if vFamily in ("cost", "static"):
			vSource = sentence
		vFound = False
		for vBlock, vPattern in vPatterns:
			vFlags = 0 if vFamily in ("cost", "static") else re.IGNORECASE
			vMatch = re.search(vPattern, vSource, vFlags)
			if not vMatch:
				continue
			if vFamily == "condition" and vBlock.startswith("if-") and vBlock != "if-other" and vFound:
				continue
			vVariant = variant(vFamily, vSource, vMatch)
			vHits.append((vFamily, vBlock, vVariant[:1].lower() + vVariant[1:]))
			if vFamily == "condition" and vBlock.startswith("if-"):
				vFound = True
	return dedupe(vHits)


def variant(family, source, match):
	"""The wording a block was found in: the clause around the match, for duplicate detection."""
	if family in ("condition", "replacement", "duration"):
		vStart = match.start()
		vEnd = len(source)
		vComma = source.find(",", match.end())
		vDot = source.find(".", match.end())
		for vStop in (vComma, vDot):
			if vStop != -1:
				vEnd = min(vEnd, vStop)
		return source[vStart:vEnd].strip()
	if family == "effect":
		return re.split(r"[,.]", source[match.start():])[0].strip()[:80]
	return match.group(0)


def dedupe(hits):
	vSeen = set()
	vResult = []
	for vHit in hits:
		if vHit[:2] in vSeen:
			continue
		vSeen.add(vHit[:2])
		vResult.append(vHit)
	# A specific if-* condition hides the generic one on the same sentence.
	vBlocks = {vBlock for vFamily, vBlock, _ in vResult if vFamily == "condition"}
	if "if-other" in vBlocks and any(vBlock.startswith("if-") and vBlock != "if-other" for vBlock in vBlocks):
		vResult = [vHit for vHit in vResult if vHit[1] != "if-other"]
	return vResult


# ==================
# MARK: Census
# ==================


def census():
	"""Every card with its sentences, their blocks, and the census tables."""
	vCards = load_cards()
	for vCard in vCards:
		gTags.update(vTag for vTag in vCard["tags"] if vTag not in KEYWORDS)
	vStatus = load_status()
	vDeckUse, vCopies, vDeckCount = load_decks()
	vReminders = {}
	for vCard in vCards:
		vCard["status"] = vStatus.get(vCard["id"], "unknown")
		vKey = vCard.get("name", "").lower()
		vCard["decks"] = vDeckUse.get(vKey, 0)
		vCard["copies"] = vCopies.get(vKey, 0) if vCard.get("type") != "Rune" else 0
		vCard["sentences"] = []
		vCard["keys"] = []
		for vWhere, vText in vCard["text"]:
			for vRaw in vText.split("\n"):
				vNorm = normalize(strip_reminders(vRaw, vReminders), vCard)
				for vSentence in sentences(vNorm):
					vCard["sentences"].append((vWhere, vSentence, classify(vSentence)))
					vCard["keys"].append(line_key(vRaw))
	vReminders = {vKeyword: vCounts.most_common(1)[0][0] for vKeyword, vCounts in vReminders.items()}
	return vCards, vReminders, vDeckCount


def line_key(line):
	"""Letters of an ability line without reminders, icons and costs: matches the recognizer's lines."""
	vText = line.replace(":rb_might:", "Might").replace(":rb_exhaust:", "Exhaust")
	vText = re.sub(r"\([^()]*\)", "", vText)
	vText = re.sub(r":rb_[a-z_0-9]+:|\{[^}]*\}", "", vText)
	vText = re.sub(r"\[(" + "|".join(DOMAINS) + r"|Rainbow)\]", "", vText)
	return re.sub(r"[^a-z]", "", vText.lower())


def load_unread(path):
	"""Lines the recognizer did not read: card id -> keys (`unread_lines`; no path: found now)."""
	vUnread = collections.defaultdict(list)
	for vLine in unread_lines(path):
		vParts = vLine.split("\t")
		if len(vParts) >= 4 and vParts[0] == "UNPARSED":
			vUnread[vParts[1]].append(line_key(vParts[3]))
	return vUnread


def is_unread(key, unread_keys):
	return any(key and vKey and (key == vKey or key in vKey or vKey in key) for vKey in unread_keys)


# ==================
# MARK: Tables
# ==================


def aggregate(cards):
	"""Per (family, block): card ids, variants, decks; plus the deck membership of each card."""
	vDeckCards = []
	vNames = {vCard.get("name", "").lower(): vCard["id"] for vCard in cards}
	for vFile in deck_files([OFFICIAL, META]):
		vSet = set()
		for vLine in open(vFile, encoding="utf-8"):
			vMatch = re.match(r"(\d+) (.+)", vLine.strip())
			if vMatch:
				vName = re.sub(r"\s*\([A-Z]+-\d+[a-z]?/\d+\)$", "", vMatch.group(2).strip()).lower()
				if vName in vNames:
					vSet.add(vNames[vName])
		vDeckCards.append(vSet)
	vBlocks = collections.defaultdict(lambda: {"cards": set(), "variants": collections.defaultdict(set)})
	for vCard in cards:
		for _, _, vHits in vCard["sentences"]:
			for vFamily, vBlock, vVariant in vHits:
				vEntry = vBlocks[(vFamily, vBlock)]
				vEntry["cards"].add(vCard["id"])
				vEntry["variants"][vVariant].add(vCard["id"])
	return vBlocks, vDeckCards


def stats(ids, by_id, deck_cards):
	"""cards, decks, copies, implemented, partial, missing of a set of card ids."""
	vStatus = collections.Counter(by_id[vId]["status"] for vId in ids)
	return {
		"cards": len(ids),
		"decks": sum(1 for vDeck in deck_cards if vDeck & ids),
		"copies": sum(by_id[vId]["copies"] for vId in ids),
		"implemented": vStatus["implemented"],
		"partial": vStatus["partial"],
		"missing": vStatus["missing"],
	}


def examples(ids, by_id, count=3):
	"""Most played card names first."""
	vSorted = sorted(ids, key=lambda vId: (-by_id[vId]["copies"], by_id[vId].get("name", "")))
	return ", ".join(by_id[vId].get("name", vId) for vId in vSorted[:count])


# Blocks too generic to name the work on a sentence (a sentence with only these is UNPLACED work).
GENERIC = {
	("cost", "power-cost-ref"), ("cost", "activated-ability"), ("condition", "if-other"),
	("target", "unit"), ("target", "self"), ("target", "it-reference"), ("target", "whose-friendly"),
	("target", "whose-enemy"), ("target", "all-each"), ("target", "battlefield"), ("target", "gear"),
	("target", "spell"), ("target", "other"), ("duration", "this-turn"),
}


# One mechanic found under two names: the work item is the first.
ALIASES = {
	("condition", "if-showed-off"): ("keyword", "Show Off"),
	("condition", "legion"): ("keyword", "Legion"),
	("condition", "level"): ("keyword", "Level"),
	("condition", "if-empowered"): ("keyword", "Empowered"),
	("keyword", "Empower"): ("effect", "empower"),
	("keyword", "Stun"): ("effect", "stun"),
	("keyword", "Buff"): ("effect", "buff-counter"),
	("keyword", "Add"): ("effect", "add-resource"),
	("keyword", "Predict"): ("effect", "predict"),
	("keyword", "Burn"): ("effect", "burn"),
	("keyword", "Equip"): ("effect", "attach-or-equip"),
	("replacement", "prevent"): ("effect", "heal-or-prevent"),
}

# Catch-all blocks: a sentence placed only by these is counted as "weakly placed".
CATCH_ALL = {
	("opening", "when-other"), ("condition", "if-other"), ("cost", "activated-ability"), ("cost", "power-cost-ref"),
}


def needed_blocks(cards, share, unread):
	"""Per card that is not implemented: the work items of its unread sentences.

	A sentence the recognizer did not read needs its new blocks (no implemented card uses them);
	with none, the known block that implemented cards use the least (its wording or parameter is
	what is missing). Without --unread, every sentence of the card counts as unread.
	"""
	vNeeded = {}
	vKinds = collections.Counter()
	for vCard in cards:
		if vCard["status"] == "implemented" or vCard.get("type") == "Rune":
			continue
		vSet = set()
		vKeys = unread.get(vCard["id"]) if unread is not None else None
		for vIndex, (_, _, vHits) in enumerate(vCard["sentences"]):
			if vKeys is not None and not is_unread(vCard["keys"][vIndex], vKeys):
				continue
			vBlocks = [(vFamily, vBlock) for vFamily, vBlock, _ in vHits if (vFamily, vBlock) not in GENERIC]
			vBlocks = list(dict.fromkeys(ALIASES.get(vKey, vKey) for vKey in vBlocks))
			vNew = [vKey for vKey in vBlocks if share.get(vKey, (0, 1))[0] == 0]
			if vNew:
				vSet.update(vNew)
				vKinds["new"] += 1
			elif vBlocks:
				vSet.add(min(vBlocks, key=lambda vKey: (share[vKey][0] / max(share[vKey][1], 1), vKey)))
				vKinds["extend"] += 1
			else:
				vSet.add(("?", "UNPLACED"))
				vKinds["unplaced"] += 1
		if not vSet:
			vKinds["no-unread-line"] += 1
		vNeeded[vCard["id"]] = vSet
	return vNeeded, vKinds


# Proposed generic blocks: each groups the work items one parametrized engine block would cover.
GROUPS = [
	("Deck dig: look at or reveal the top N, take what matches, recycle the rest", [
		("effect", "look-at-or-reveal"), ("effect", "recycle"), ("effect", "predict"), ("effect", "mill-to-trash"),
		("effect", "put-on-top-or-bottom"), ("effect", "burn"), ("opening", "when-recycle-or-channel"),
	]),
	("Staged choices: several targets, players, runes, legends", [
		("target", "up-to-n"), ("effect", "choose-target"), ("effect", "choose-player"), ("effect", "name-choice"),
		("target", "rune"), ("target", "legend"), ("target", "ability"), ("target", "filter-token"),
		("target", "filter-cost"), ("target", "filter-keyword"), ("target", "in-combat"), ("target", "where-here"),
		("target", "where-battlefield"), ("target", "where-base"), ("target", "card-in-hand"), ("effect", "choose-one"),
		("effect", "redirect"),
	]),
	("State queries: one condition and quantity language for if, while, unless, for each, equal to", [
		("condition", "while"), ("condition", "if-at-battlefield"), ("condition", "if-tag-or-type"),
		("condition", "if-might"), ("condition", "if-played-this-turn"), ("condition", "if-hand-or-trash-count"),
		("condition", "unless"), ("condition", "otherwise"), ("condition", "if-points"), ("condition", "if-you-do"),
		("condition", "count-expression"), ("condition", "value-expression"), ("condition", "if-paid-additional"),
		("keyword", "Mighty"), ("keyword", "Empowered"), ("duration", "next-turn"), ("duration", "until"),
	]),
	("Play from a zone with a cost rule: trash, hand, banished, face down; ignore, reduce, raise, restrict", [
		("effect", "play-from-zone"), ("cost", "ignore-cost"), ("target", "card-in-trash"), ("effect", "banish"),
		("static", "play-destination"), ("cost", "cost-reduction"), ("cost", "cost-increase"),
		("cost", "resource-restriction"), ("cost", "ability-restriction"), ("cost", "additional-cost"),
		("cost", "spend-xp"), ("cost", "exhaust-cost"), ("cost", "pay-optional"), ("keyword", "Show Off"),
		("keyword", "Hidden"), ("keyword", "Accelerate"), ("keyword", "Repeat"), ("keyword", "Deploy"),
		("effect", "hide-or-facedown"),
	]),
	("Event triggers: one `when` with an event name and a filter", [
		("opening", "when-other"), ("opening", "when-exhaust-or-ready"), ("opening", "once-each-turn"),
		("opening", "when-draw"), ("opening", "when-unit-attacks"), ("opening", "when-discard"),
		("opening", "when-take-damage"), ("opening", "when-choose"), ("opening", "when-buff"), ("opening", "when-move"),
		("opening", "when-dies-other"), ("opening", "end-of-turn"), ("opening", "when-kill"), ("opening", "when-score"),
		("opening", "when-equip-or-attach"), ("opening", "when-showdown"), ("opening", "when-dies-self"),
		("opening", "when-conquer-or-hold"), ("opening", "first-time-each-turn"), ("opening", "when-attack-or-defend"),
		("opening", "when-play-self"), ("keyword", "Deathknell"),
	]),
	("Replacements and prohibitions: would ... instead, prevent, can't, must", [
		("replacement", "would"), ("replacement", "instead"), ("effect", "heal-or-prevent"), ("replacement", "must"),
		("replacement", "cant"), ("replacement", "dont"), ("replacement", "also"), ("static", "trigger-doubling"),
	]),
	("Verb parameters: existing effects with new arguments (amount, place, group, duration)", [
		("effect", "move"), ("effect", "kill"), ("effect", "draw"), ("effect", "might-mod"), ("effect", "deal"),
		("effect", "ready"), ("effect", "exhaust"), ("effect", "return-to-hand"), ("effect", "discard"),
		("effect", "give-keyword"), ("effect", "buff-counter"), ("effect", "empower"), ("effect", "attach-or-equip"),
		("effect", "recall"), ("effect", "gain-xp"), ("effect", "stun"), ("effect", "token"), ("effect", "counter"),
		("effect", "score"), ("effect", "enters-ready"), ("effect", "add-resource"), ("keyword", "Shield"),
		("keyword", "Assault"), ("keyword", "Ganking"), ("keyword", "Deflect"), ("keyword", "Reaction"),
		("keyword", "Action"), ("keyword", "Level"), ("keyword", "Legion"),
	]),
	("Control, copies and rule changes", [
		("effect", "take-control"), ("effect", "copy"), ("effect", "might-set"), ("effect", "extra-turn"),
		("static", "tag-grant"), ("static", "granted-ability"), ("static", "rule-change"),
	]),
]


def group_plan(needed, by_id):
	"""Groups in greedy order (most deck copies completed first): name, cards touched, cards completed,
	copies the group completes if done first. Work items in no group form a last group "Other"."""
	vGroups = [(vName, set(vItems)) for vName, vItems in GROUPS]
	vAll = set().union(*(vItems for _, vItems in vGroups))
	vOther = {vKey for vSet in needed.values() for vKey in vSet} - vAll
	if vOther:
		vGroups.append(("Other: " + ", ".join(sorted(vBlock for _, vBlock in vOther)), vOther))
	vRemaining = {vId: set(vSet) for vId, vSet in needed.items() if vSet}
	vFirst = {
		vName: sum(by_id[vId]["copies"] for vId, vSet in vRemaining.items() if vSet <= vItems)
		for vName, vItems in vGroups
	}
	vRows = []
	while vGroups:
		def gain(group):
			return sum(by_id[vId]["copies"] for vId, vSet in vRemaining.items() if vSet <= group[1])

		vBest = max(vGroups, key=lambda vGroup: (gain(vGroup), vGroup[0]))
		vGroups.remove(vBest)
		vTouched = {vId for vId, vSet in vRemaining.items() if vSet & vBest[1]}
		vDone = set()
		for vId in vTouched:
			vRemaining[vId] -= vBest[1]
			if not vRemaining[vId]:
				vDone.add(vId)
		for vId in vDone:
			del vRemaining[vId]
		vRows.append((vBest[0], vTouched, vDone, vFirst[vBest[0]]))
	return vRows


def plan(needed, by_id, rounds):
	"""Greedy order: each round the block with the most deck copies unlocked (k blocks left: 1/k)."""
	vRemaining = {vId: set(vSet) for vId, vSet in needed.items() if vSet}
	vSteps = []
	for _ in range(rounds):
		vScore = collections.Counter()
		vExact = collections.Counter()
		vExactCards = collections.defaultdict(set)
		for vId, vSet in vRemaining.items():
			for vBlock in vSet:
				if vBlock == ("?", "UNPLACED"):
					continue
				vScore[vBlock] += by_id[vId]["copies"] / len(vSet)
				if len(vSet) == 1:
					vExact[vBlock] += by_id[vId]["copies"]
					vExactCards[vBlock].add(vId)
		if not vScore:
			break
		vBest = max(vScore, key=lambda vBlock: (vScore[vBlock] + vExact[vBlock], vBlock))
		vUsers = {vId for vId, vSet in vRemaining.items() if vBest in vSet}
		for vId in vUsers:
			vRemaining[vId].discard(vBest)
		vDone = {vId for vId in vUsers if not vRemaining[vId]}
		vSteps.append((vBest, vUsers, vDone))
		for vId in vDone:
			del vRemaining[vId]
	return vSteps


def keyword_rows(cards, reminders, by_id, deck_cards):
	"""Per keyword: its cards, reminder text, automatic and hand verdicts."""
	vRows = []
	for vKeyword in KEYWORDS:
		vIds = set()
		for vCard in cards:
			if vKeyword == "Equipment" and "Equipment" in vCard["tags"]:
				vIds.add(vCard["id"])
			for _, _, vHits in vCard["sentences"]:
				if any(vFamily == "keyword" and vBlock == vKeyword for vFamily, vBlock, _ in vHits):
					vIds.add(vCard["id"])
		vReminder = reminders.get(vKeyword, "")
		vNorm = normalize(vReminder, {"name": ""}) if vReminder else ""
		vFamilies = set()
		for vSentence in sentences(vNorm):
			vFamilies.update(vFamily for vFamily, _, _ in classify(vSentence))
		vAuto = "blocks" if vFamilies & {"opening", "effect", "static", "condition"} else "rule"
		vHand = KEYWORD_VERDICTS.get(vKeyword, ("?", ""))
		vRows.append((vKeyword, stats(vIds, by_id, deck_cards), vNorm, vAuto, vHand, vIds))
	vRows.sort(key=lambda vRow: -vRow[1]["copies"])
	return vRows


def md_table(header, rows):
	vLines = ["| " + " | ".join(header) + " |", "|" + "|".join("---" for _ in header) + "|"]
	for vRow in rows:
		vLines.append("| " + " | ".join(str(vCell).replace("|", "/") for vCell in vRow) + " |")
	return "\n".join(vLines)


def main():
	vArgs = sys.argv[1:]
	vMd = None
	vUnreadAsked = False
	vUnreadPath = None
	vDump = False
	vUnplaced = 0
	vIndex = 0
	while vIndex < len(vArgs):
		vArg = vArgs[vIndex]
		if vArg == "--md":
			vMd = vArgs[vIndex + 1]
			vIndex += 1
		elif vArg == "--dump":
			vDump = True
		elif vArg == "--unread":
			vUnreadAsked = True
			if vIndex + 1 < len(vArgs) and not vArgs[vIndex + 1].startswith("--"):
				vUnreadPath = vArgs[vIndex + 1]
				vIndex += 1
		elif vArg == "--unplaced":
			vUnplaced = int(vArgs[vIndex + 1])
			vIndex += 1
		else:
			sys.exit(f"census: unknown argument '{vArg}' (usage: -h)")
		vIndex += 1

	vCards, vReminders, vDeckCount = census()
	vById = {vCard["id"]: vCard for vCard in vCards}
	vBlocks, vDeckCards = aggregate(vCards)
	vKnown = set()
	for vKey, vEntry in vBlocks.items():
		if any(vById[vId]["status"] == "implemented" for vId in vEntry["cards"]):
			vKnown.add(vKey)

	if vDump:
		for vCard in vCards:
			for vWhere, vSentence, vHits in vCard["sentences"]:
				vTags = " ".join(f"{vFamily}:{vBlock}" for vFamily, vBlock, _ in vHits)
				print(f"{vCard['status'][:4]} {vCard['copies']:3} {vCard.get('name', '')[:28]:28} | {vSentence} || {vTags}")
		return

	# ============
	#  Unplaced sentences
	vUnplacedRows = collections.defaultdict(set)
	vSentenceCount = 0
	vAbilityCards = set()
	for vCard in vCards:
		for _, vSentence, vHits in vCard["sentences"]:
			vSentenceCount += 1
			if not any(vFamily in PLACING for vFamily, _, _ in vHits):
				vUnplacedRows[vSentence].add(vCard["id"])
				vAbilityCards.add(vCard["id"])
	vUnplacedCount = sum(len(vIds) for vIds in vUnplacedRows.values())
	vWeak = 0
	for vCard in vCards:
		for _, _, vHits in vCard["sentences"]:
			vPlacing = {(vFamily, vBlock) for vFamily, vBlock, _ in vHits if vFamily in PLACING}
			if vPlacing and vPlacing <= CATCH_ALL:
				vWeak += 1

	vOut = []
	vOut.append(f"cards {len(vCards)}, sentences {vSentenceCount}, decks {vDeckCount}")
	vOut.append(
		f"unplaced sentences {vUnplacedCount} ({len(vUnplacedRows)} distinct) on {len(vAbilityCards)} cards"
	)
	vOut.append(f"weakly placed sentences (only catch-all blocks: {', '.join(vBlock for _, vBlock in sorted(CATCH_ALL))}): {vWeak}")
	vOut.append(f"known blocks (used by an implemented card): {len(vKnown)} of {len(vBlocks)}")

	# ============
	#  Blocks by family
	vFamilyRows = collections.defaultdict(list)
	for (vFamily, vBlock), vEntry in vBlocks.items():
		vStats = stats(vEntry["cards"], vById, vDeckCards)
		vFamilyRows[vFamily].append((vBlock, vStats, vEntry, (vFamily, vBlock) in vKnown))
	vMdParts = []
	for vFamily in ["keyword"] + [vName for vName, _ in FAMILIES]:
		vRows = sorted(vFamilyRows[vFamily], key=lambda vRow: (-vRow[1]["copies"], -vRow[1]["cards"]))
		vOut.append("")
		vOut.append(f"== {vFamily}: block, cards, decks, copies, impl/part/miss, known, variants, examples")
		vTable = []
		for vBlock, vStats, vEntry, vIsKnown in vRows:
			vOut.append(
				f"  {vBlock:30} {vStats['cards']:4} {vStats['decks']:3} {vStats['copies']:4}"
				f"  {vStats['implemented']:3}/{vStats['partial']:3}/{vStats['missing']:3}"
				f"  {'yes' if vIsKnown else 'NEW':3} {len(vEntry['variants']):3}  {examples(vEntry['cards'], vById)}"
			)
			vTable.append((
				f"`{vBlock}`", vStats["cards"], vStats["decks"], vStats["copies"],
				f"{vStats['implemented']}/{vStats['partial']}/{vStats['missing']}",
				"yes" if vIsKnown else "**new**", len(vEntry["variants"]), examples(vEntry["cards"], vById),
			))
		vMdParts.append(f"### Family: {vFamily}\n\n" + md_table(
			["Block", "Cards", "Decks", "Copies", "Impl/Part/Miss", "Known", "Wordings", "Examples"], vTable
		))

	# ============
	#  Keywords
	vKeywordTable = []
	vOut.append("")
	vOut.append("== keywords: name, cards, decks, copies, impl/part/miss, auto, hand verdict, reminder")
	for vKeyword, vStats, vReminder, vAuto, vHand, _ in keyword_rows(vCards, vReminders, vById, vDeckCards):
		vOut.append(
			f"  {vKeyword:14} {vStats['cards']:4} {vStats['decks']:3} {vStats['copies']:4}"
			f"  {vStats['implemented']:3}/{vStats['partial']:3}/{vStats['missing']:3}  {vAuto:6} {vHand[0]:6} {vReminder[:90]}"
		)
		vKeywordTable.append((
			vKeyword, vStats["cards"], vStats["decks"], vStats["copies"],
			f"{vStats['implemented']}/{vStats['partial']}/{vStats['missing']}", vAuto, vHand[0], vHand[1], vReminder,
		))

	# ============
	#  Duplicate wordings
	vDupTable = []
	vOut.append("")
	vOut.append("== wordings per block (blocks with 4 or more wordings): block, wordings, top wordings")
	for (vFamily, vBlock), vEntry in sorted(vBlocks.items(), key=lambda vItem: -len(vItem[1]["variants"])):
		if vFamily in ("target", "keyword", "duration") or len(vEntry["variants"]) < 4:
			continue
		vTop = sorted(vEntry["variants"].items(), key=lambda vItem: -len(vItem[1]))[:6]
		vText = "; ".join(f"\"{vVariant}\" ({len(vIds)})" for vVariant, vIds in vTop)
		vOut.append(f"  {vFamily}:{vBlock:28} {len(vEntry['variants']):3}  {vText[:300]}")
		vDupTable.append((f"{vFamily}: `{vBlock}`", len(vEntry["variants"]), vText[:400]))

	# ============
	#  Plan
	vShare = {}
	for vKey, vEntry in vBlocks.items():
		vShare[vKey] = (
			sum(1 for vId in vEntry["cards"] if vById[vId]["status"] == "implemented"), len(vEntry["cards"])
		)
	vUnread = load_unread(vUnreadPath) if vUnreadAsked else None
	vNeeded, vKinds = needed_blocks(vCards, vShare, vUnread)
	vTotalCopies = sum(vCard["copies"] for vCard in vCards)
	vDoneCopies = sum(vCard["copies"] for vCard in vCards if vCard["status"] == "implemented")
	vNoLine = {vId for vId, vSet in vNeeded.items() if not vSet}
	vOut.append("")
	vOut.append(
		f"== work: unread sentences needing a new block {vKinds['new']}, extending a known block"
		f" {vKinds['extend']}, unplaced {vKinds['unplaced']}"
		+ ("" if vUnread is not None else " (no --unread: every sentence of an unfinished card counts)")
	)
	vOut.append(
		f"   deck copies (non-rune) {vTotalCopies}, implemented {vDoneCopies};"
		f" unfinished cards with no unread line matched: {len(vNoLine)}"
		f" ({sum(vById[vId]['copies'] for vId in vNoLine)} copies): {examples(vNoLine, vById, 8)}"
	)

	# ============
	#  Work items: every block an unfinished card needs, with the cards it alone would complete
	vWork = collections.defaultdict(set)
	for vId, vSet in vNeeded.items():
		for vKey in vSet:
			vWork[vKey].add(vId)
	vWorkTable = []
	vOut.append("== work items: block, known, cards needing it, decks, copies, copies it alone completes, examples")
	vWorkRows = []
	for vKey, vIds in vWork.items():
		vAlone = {vId for vId in vIds if vNeeded[vId] == {vKey}}
		vStats = stats(vIds, vById, vDeckCards)
		vWorkRows.append((vKey, vStats, vAlone))
	vWorkRows.sort(key=lambda vRow: (-vRow[1]["copies"], -vRow[1]["cards"]))
	for vKey, vStats, vAlone in vWorkRows:
		vKnownText = "new" if vShare.get(vKey, (0, 0))[0] == 0 else "extend"
		vAloneCopies = sum(vById[vId]["copies"] for vId in vAlone)
		vOut.append(
			f"  {vKey[0] + ':' + vKey[1]:36} {vKnownText:6} {vStats['cards']:4} {vStats['decks']:3} {vStats['copies']:5}"
			f" {vAloneCopies:5}  {examples(vWork[vKey], vById, 4)}"
		)
		vWorkTable.append((
			f"{vKey[0]}: `{vKey[1]}`", vKnownText, vStats["cards"], vStats["decks"], vStats["copies"], vAloneCopies,
			examples(vWork[vKey], vById, 4),
		))

	# ============
	#  Groups
	vOut.append("")
	vOut.append("== groups (greedy): cards touched, copies touched, cards completed, copies completed, cumulative, copies if first, decks complete, name")
	vGroupTable = []
	vCumulative = vDoneCopies
	vComplete = {vId for vId, vCard in vById.items() if vCard["status"] == "implemented" or vCard.get("type") == "Rune"}
	for vName, vTouched, vDone, vFirstCopies in group_plan(vNeeded, vById):
		vComplete |= vDone
		vDecksDone = sum(1 for vDeck in vDeckCards if vDeck <= vComplete)
		vStepCopies = sum(vById[vId]["copies"] for vId in vDone)
		vCumulative += vStepCopies
		vTouchedCopies = sum(vById[vId]["copies"] for vId in vTouched)
		vOut.append(
			f"  {len(vTouched):4} {vTouchedCopies:5} {len(vDone):4} {vStepCopies:5} {vCumulative:6} {vFirstCopies:5} {vDecksDone:3}  {vName[:110]}"
			f"  [{examples(vDone, vById, 4)}]"
		)
		vGroupTable.append((
			vName, len(vTouched), vTouchedCopies, len(vDone), vStepCopies,
			f"{vCumulative} ({100 * vCumulative / vTotalCopies:.0f}%)", vFirstCopies, vDecksDone, examples(vDone, vById, 5),
		))

	# ============
	#  Greedy plan
	vSteps = plan(vNeeded, vById, 40)
	vOut.append("")
	vOut.append("== plan: block, cards needing it, copies of them, cards completed, copies completed, cumulative copies")
	vPlanTable = []
	vCumulative = vDoneCopies
	for vBlock, vUsers, vDone in vSteps:
		vUserCopies = sum(vById[vId]["copies"] for vId in vUsers)
		vStepCopies = sum(vById[vId]["copies"] for vId in vDone)
		vCumulative += vStepCopies
		vOut.append(
			f"  {vBlock[0] + ':' + vBlock[1]:36} {len(vUsers):4} {vUserCopies:5} {len(vDone):4} {vStepCopies:5} {vCumulative:6}"
			f"  {examples(vDone, vById, 4)}"
		)
		vPlanTable.append((
			f"{vBlock[0]}: `{vBlock[1]}`", len(vUsers), vUserCopies, len(vDone), vStepCopies,
			f"{vCumulative} ({100 * vCumulative / vTotalCopies:.0f}%)", examples(vDone, vById, 4),
		))

	if vUnplaced:
		vOut.append("")
		vOut.append("== unplaced sentences: cards, copies, sentence")
		vSorted = sorted(
			vUnplacedRows.items(), key=lambda vItem: -sum(vById[vId]["copies"] for vId in vItem[1])
		)
		for vSentence, vIds in vSorted[:vUnplaced]:
			vOut.append(f"  {len(vIds):3} {sum(vById[vId]['copies'] for vId in vIds):4}  {vSentence[:150]}")

	print("\n".join(vOut))

	if vMd:
		vParts = [
			"<!-- generated by ax.py rift census --md; do not edit by hand -->",
			"## Keywords\n\n" + md_table(
				["Keyword", "Cards", "Decks", "Copies", "Impl/Part/Miss", "Auto", "Verdict", "Why", "Reminder (normalized)"],
				vKeywordTable,
			),
			"## Work items\n\n" + md_table(
				["Block", "Kind", "Cards needing it", "Decks", "Copies", "Copies it alone completes", "Examples"],
				vWorkTable,
			),
			"## Groups (greedy)\n\n" + md_table(
				["Group", "Cards touched", "Their copies", "Cards completed", "Copies completed", "Cumulative copies", "Copies if done first", "Decks complete", "Completed (examples)"],
				vGroupTable,
			),
			"## Plan (greedy)\n\n" + md_table(
				["Block", "Cards needing it", "Their copies", "Cards completed", "Copies completed", "Cumulative copies", "Completed (examples)"],
				vPlanTable,
			),
			"## Wordings per block\n\n" + md_table(["Block", "Wordings", "Most common wordings (cards)"], vDupTable),
			"## Blocks by family\n\n" + "\n\n".join(vMdParts),
		]
		with open(vMd, "w", encoding="utf-8", newline="\n") as vFile:
			vFile.write("\n\n".join(vParts) + "\n")


if __name__ == "__main__":
	main()
