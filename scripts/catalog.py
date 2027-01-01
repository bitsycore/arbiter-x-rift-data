r"""Writes the card list (games/riftbound/data/cards/<set>.yaml) from the tcgexplorer catalogue.

The catalogue is the one source of card data: bitsycore/tcgexplorer-data publishes it. A card that is
wrong there is reported as an issue of the game; the list is then imported again, never
patched here. Format: games/riftbound/data/cards/README.md.

Usage:
	mkdir -p /tmp/catalog && cd /tmp/catalog && gh release download riftbound-data \
		-R bitsycore/tcgexplorer-data -p 'set-*-en-v1.json.gz' && gunzip -f *.gz && cd -
	python3 ax.py rift catalog /tmp/catalog games/riftbound/data/cards

Kept: the standard printing of each card in the main sets, oldest set first (a later printing of
the same name is listed in `reprints`). Left out: alternate arts, overnumbered and signed
printings, promotional sets, entries without a type, and entries without English text.
"""
import json
import os
import re
import sys

# The main sets, in the order they were released.
SET_NAMES = {"OGN": "Origins", "OGS": "Proving Grounds", "SFD": "Spiritforged", "UNL": "Unleashed",
	"VEN": "Vendetta", "RAD": "Radiance"}
MAIN_SETS = list(SET_NAMES)

def normalized(name):
	vName = name.strip().replace("’", "'").replace(" - ", ", ")
	while vName.endswith(")") and " (" in vName:
		vName = vName[: vName.rfind(" (")]
	return vName.lower()

def yaml_value(value):
	if isinstance(value, int):
		return str(value)
	if re.fullmatch(r"[A-Za-z][A-Za-z0-9 '!.\-]*", value) and not value.endswith(" ") and value.lower() not in ("yes", "no", "true", "false", "on", "off", "null"):
		return value
	return json.dumps(value, ensure_ascii=False)

def entry(card):
	vText = card["text"]
	vClass = card["classification"]
	vAttributes = card.get("attributes") or {}
	vType = vClass.get("type")
	vEntry = {"id": card["printingKey"], "name": vText["name"], "type": vType}
	# A card printed with several types ("Unit Gear"): the catalogue lists them all in
	# `types`, the first one being `type`.
	vAlso = [vOther for vOther in vClass.get("types") or [] if vOther != vType]
	if vAlso:
		vEntry["also"] = vAlso
	if vClass.get("supertype"):
		vEntry["supertype"] = vClass["supertype"]
	vEntry["domains"] = [vDomain.capitalize() for vDomain in vClass.get("domains", [])]
	if vAttributes.get("cost") is not None:
		vEntry["energy"] = vAttributes["cost"]
	if vAttributes.get("secondary") is not None:
		vEntry["power"] = vAttributes["secondary"]
	if vType != "Gear" and vAttributes.get("primary") is not None:
		vEntry["might"] = vAttributes["primary"]
	if card.get("tags"):
		vEntry["tags"] = card["tags"]
	if vClass.get("rarity"):
		vEntry["rarity"] = vClass["rarity"]
	if vText.get("rules"):
		vEntry["text"] = vText["rules"]
	vBonus = (vAttributes.get("primary") or 0) if vType == "Gear" else 0
	if vType == "Gear" and (vBonus or vText.get("attached")):
		vEntry["equipment"] = {}
		if vBonus:
			vEntry["equipment"]["might"] = vBonus
		if vText.get("attached"):
			vEntry["equipment"]["text"] = vText["attached"]
	return vEntry

def main():
	vCatalogDir, vOutDir = sys.argv[1:3]
	vBySet = {vSet: [] for vSet in MAIN_SETS}
	vSeen = {}
	vSkipped = []
	for vSet in MAIN_SETS:
		vFile = json.load(open(os.path.join(vCatalogDir, f"set-{vSet}-en-v1.json"), encoding="utf-8"))
		for vCard in vFile["cards"]:
			if (vCard["artwork"].get("treatment") or "STANDARD") != "STANDARD":
				continue
			if vCard["text"].get("language") != "ENGLISH" or not vCard["classification"].get("type"):
				vSkipped.append(f'{vCard["printingKey"]} {vCard["text"]["name"]}')
				continue
			vEntry = entry(vCard)
			vKey = normalized(vEntry["name"])
			if vKey in vSeen:
				vSeen[vKey].setdefault("reprints", []).append(vEntry["id"])
				continue
			vSeen[vKey] = vEntry
			vBySet[vSet].append(vEntry)
	os.makedirs(vOutDir, exist_ok=True)
	for vSet, vEntries in vBySet.items():
		vLines = []
		for vEntry in vEntries:
			vPrefix = "- "
			for vKey, vValue in vEntry.items():
				if isinstance(vValue, list):
					vLines.append(f"{vPrefix}{vKey}: [{', '.join(yaml_value(vItem) for vItem in vValue)}]")
				elif isinstance(vValue, dict):
					vLines.append(f"{vPrefix}{vKey}:")
					vLines.extend(f"    {vSubKey}: {yaml_value(vSubValue)}" for vSubKey, vSubValue in vValue.items())
				else:
					vLines.append(f"{vPrefix}{vKey}: {yaml_value(vValue)}")
				vPrefix = "  "
		with open(os.path.join(vOutDir, f"{vSet.lower()}.yaml"), "w", encoding="utf-8", newline="\n") as vOut:
			vOut.write("\n".join(vLines) + "\n")
	print(sum(len(vEntries) for vEntries in vBySet.values()), "cards;", len(vSkipped), "skipped:", ", ".join(vSkipped))

if __name__ == "__main__":
	main()
