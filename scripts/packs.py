"""Where the pack folders keep their files, for the scripts here (standard library only).

A card pack is a folder with `manifest.yaml` and `cards/<set>.yaml`; a deck pack a folder with
`manifest.yaml` and `decks/<legend>/<level>.txt`. A folder of packs holds several of them.
"""
import glob
import os
import re
import subprocess
import sys

# The repository, wherever the script is run from: the default paths start there.
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))))
PACKS = os.path.join(ROOT, "games/riftbound/data/packs")
CARDS = os.path.join(ROOT, "games/riftbound/data/cards")


def is_kind(folder, kind):
	"""Whether `folder` holds a manifest of that kind (`cards` or `decks`)."""
	vManifest = os.path.join(folder, "manifest.yaml")
	if not os.path.isfile(vManifest):
		return False
	return any(vLine.strip() == f"kind: {kind}" for vLine in open(vManifest, encoding="utf-8"))


def pack_dirs(path, kind):
	"""Pack folders of a kind: the folder itself, or each one in it."""
	if is_kind(path, kind):
		return [path]
	return [vDir for vDir in sorted(glob.glob(os.path.join(path, "*"))) if is_kind(vDir, kind)]


def card_files(path=PACKS):
	"""Card files (`cards/*.yaml`) of every card pack at `path`."""
	return [vFile for vDir in pack_dirs(path, "cards") for vFile in sorted(glob.glob(os.path.join(vDir, "cards", "*.yaml")))]


def pack_cards(path):
	"""The cards of the card packs at `path`: {"id", "name", "set", "type", "status"} each."""
	vCards = []
	vCard = None
	for vFile in card_files(path):
		for vLine in open(vFile, encoding="utf-8"):
			if vLine.startswith("- id: "):
				vId = vLine[6:].strip()
				vCard = {"id": vId, "set": vId.removeprefix("rb:").split("-")[0]}
				vCards.append(vCard)
			vMatch = re.match(r"  (name|card_type|status): (.*)", vLine)
			if vMatch and vCard is not None:
				vKey = "type" if vMatch.group(1) == "card_type" else vMatch.group(1)
				vValue = vMatch.group(2).strip()
				if vKey == "name":
					vValue = vValue.strip("\"'").replace("''", "'")
				vCard[vKey] = vValue
	return vCards


def deck_files(paths):
	"""Deck list files: each `.txt` given, or every `.txt` under each folder given (any depth)."""
	vFiles = []
	for vPath in paths:
		if os.path.isfile(vPath):
			vFiles.append(vPath)
		else:
			vFiles += sorted(glob.glob(os.path.join(vPath, "**", "*.txt"), recursive=True))
	return vFiles


def deck_name(file):
	"""A list's name as the engine gives it: `<legend>--<level>`."""
	vLegend = os.path.basename(os.path.dirname(file))
	return f"{vLegend}--{os.path.splitext(os.path.basename(file))[0]}"


def unread_lines(file=None):
	"""The recognizer's unread lines (`UNPARSED<TAB>id<TAB>type<TAB>line`): those of `file`, or
	the ones `arbiter-x-kernel-rift-cli pack unread` finds now (cargo builds it if it has to)."""
	if file:
		with open(file, encoding="utf-8", errors="replace") as vHandle:
			return vHandle.read().splitlines()
	print("Reading the card text (a first build takes a minute)...", file=sys.stderr, flush=True)
	vResult = subprocess.run(
		["cargo", "run", "-q", "--release", "--locked", "--manifest-path", os.path.join(ROOT, "games/riftbound/Cargo.toml"),
			"-p", "arbiter-x-kernel-rift-cli", "--", "pack", "unread", CARDS, PACKS],
		cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, encoding="utf-8", errors="replace")
	if vResult.returncode != 0:
		raise SystemExit("`arbiter-x-kernel-rift-cli pack unread` failed: run it from the repository to see why")
	return vResult.stdout.splitlines()


OFFICIAL = os.path.join(PACKS, "riftbound-starter.decks")
META = os.path.join(PACKS, "riftbound-meta.decks")
