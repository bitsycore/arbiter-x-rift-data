"""Build the card art pack (`riftbound-arts.axpak`) for the graphical client: downloads the card
catalogue and every card's image from Riot's servers, then packs them. One command:

	python3 ax.py rift art

Usage:
	python3 ax.py rift art [--catalog DIR] [--cache DIR ...] [--out FILE] [--height N] [--offline] [--update]
	python3 ax.py rift art --recode PACK.axpak [--out FILE]
	python3 ax.py rift art --links [--out FILE]
	python3 ax.py rift art --static FOLDER [--pack PACK.axpak]

- The catalogue: the tcgexplorer release (https://github.com/bitsycore/tcgexplorer-data, release
  `riftbound-data`, the files `set-*-en-v1.json.gz`; public), downloaded into
  `target/art/catalog` the first time (`--update` downloads it again). Each printing's `artwork`
  gives `imageUrl`, `thumbnailUrl`, `displayUrl` (on Riot's hosts) and `artist`.
- The images: the largest rendition of each card (display, then image, then thumbnail), downloaded
  into `target/art/images` (named by the SHA-256 of their URL) when no cache has that one yet; 8 at a
  time, only from the catalogue's image hosts. About 1,100 images, 140 MB (2026-12-14): the first
  run takes a few minutes, later runs download only new cards.
- `--catalog`: another catalogue folder (nothing is downloaded for it).
- `--cache`: more folders of images named by the SHA-256 of their URL
  (or `<hash>.1`, as an app's cache keeps them), searched after `target/art/images`.
- The tokens a game makes (Recruit, Gold, Mech…): their printings in the catalogue (`TOKENS`),
  packed like cards; `tokens:` in the index names the image of each kind.
- The icons: Riot's Riftbound glyphs (`GLYPH_BASE`, 24 by 24 SVG files: the domain runes, any
  rune, Might, Exhaust, Energy 0 to 12, the card types), downloaded into `target/art/glyphs`
  and written into the index as shapes (`icons:`, each a path with a color or a gradient), the
  files themselves under `icons/`.
- The card backs: one picture (`BACK_URL`, the English Wikipedia's file of the blue back),
  downloaded into `target/art/backs`, packed as the card `back-main`; the two other backs are
  made from it by its colors (`recolored`): `back-rune`, the white back of the Rune Deck, and
  `back-dark`, the black back of legends and battlefields.
- `--offline`: download nothing; cards with no image on disk are listed as missing.
- `--out`: the pack (default `target/art/riftbound-arts.axpak`).
- `--height`: the height of a portrait card in the pack (default 720; landscape cards keep the
  same long side).
- `--links`: a pack with no card image in it (`target/art/riftbound-links.axpak`, well under
  1 MB): each card has the address of its image on Riot's host (`LINK_HOST`, asked at the
  pack's size as WebP) in place of a file, and the client fetches each as it is needed when
  the player allows it (`games/riftbound/client/src/riftbound/art.rs`). The card backs and the icons, which have
  no such address, are in it as files. No card image is downloaded to build it. It is what a
  build that is given away or put online holds.
- `--embed ID,ID` (with `--links`): these images of the art pack as files in the pack of
  addresses (the menus' wall, the table's painting: what the client wants at once). They are
  art: only for a site whose owner chose to host it (`ax.py table release-web --art`).
- `--static FOLDER`: the images of an art pack (`--pack`, default the one in `target/art`) as
  plain files, each at the path its address has on Riot's host
  (`FOLDER/sanity/images/…/HASH-744x1039.png`; the bytes are the pack's WebP, whatever the
  name says). A web page given this folder as its `art/` gets every image from its own
  server and never asks Riot's (`games/riftbound/docs/DEPLOY.md`). It is the art itself: only for a
  server whose owner chose to host it.
- `--recode`: rewrite a pack's JPEG images as WebP (the pack's own images: no caches needed),
  keeping its index otherwise.

The pack is a pack folder of `kind: arts` (see `games/riftbound/engine/src/pack.rs`), zipped like
any `*.axpak`: `riftbound-art.arts/manifest.json` (format, kind, id, uses), `index.json` (card id
-> file, artist, size, landscape; the cards missing; `tokens`; `icons`) and one WebP image per card under `art/`
(quality 80: about half the size of the JPEGs of quality 86 it replaced, and drawn the same;
the client decodes both). It adds
up with the other packs: put it beside `riftbound.axpak`, or zip it with them
(`arbiter-x-kernel-rift-cli pack zip`). Card ids are the card list's (`games/riftbound/data/cards/*.yaml`, the
printing key without the `rb:` prefix). Needs Pillow (`pip install pillow`). Riot Games owns the
art: the images and the pack stay on your own machine; never commit or publish them.
"""

import argparse
import colorsys
import concurrent.futures
import glob
import gzip
import hashlib
import io
import json
import os
import re
import sys
import time
import urllib.parse
import xml.etree.ElementTree
import zipfile

from PIL import Image, ImageDraw, ImageOps

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))))
ART = os.path.join(ROOT, "target", "art")
sys.path.insert(0, os.path.join(ROOT, "tools"))
import artpack  # noqa: E402

DEFAULT_CATALOG = os.path.join(ART, "catalog")
DOWNLOADS = os.path.join(ART, "images")
CATALOG_RELEASE = "https://api.github.com/repos/bitsycore/tcgexplorer-data/releases/tags/riftbound-data"
# Only these hosts serve the catalogue's images.
IMAGE_HOSTS = {"cmsassets.rgpub.io", "cdn.playloltcg.com"}
USER_AGENT = "arbiter-x-art-pack/1.0"
# What is larger is neither a card's image nor a set of the catalogue.
LARGEST = 20_000_000
RENDITIONS = ("displayUrl", "imageUrl", "thumbnailUrl")
# The tokens a game makes, by the name in their generated card id (`token:recruit:1`), with the
# catalogue printings that show one (the first with an image is used; some exist only in the
# Chinese printing run, their picture the same).
TOKENS = {
	"recruit": ["ven-t04", "ogn-271-298"],
	"sprite": ["unl-t07", "ogn-274-298"],
	"gold": ["unl-t05", "sfd-t03"],
	"bird": ["unl-t02", "rad-t01-sc"],
	"reflection": ["unl-t06"],
	"mech": ["sfd-t01", "ven-t03", "rad-t06-sc"],
	"sand-soldier": ["sfd-t02"],
	"bomb": ["rad-t02-sc"],
	"shadow-clone": ["ven-t05"],
	"tentacle": ["ven-t06"],
}
# Riot's Riftbound glyphs (SVG, 24 by 24).
GLYPH_BASE = "https://assetcdn.rgpub.io/public/live/riot-shared/player-experiences/riot-glyphs/rb/latest/"
GLYPHS = [
	"rune_fury", "rune_calm", "rune_mind", "rune_body", "rune_chaos", "rune_order", "rune_rainbow",
	"colorless", "might", "exhaust", "champion", "artist",
	"card_type_unit", "card_type_spell", "card_type_gear", "card_type_battlefield", "card_type_legend",
	"card_type_rune", *[f"energy_{vCost}" for vCost in range(13)],
]
GLYPH_FILES = os.path.join(ART, "glyphs")
# The back of a card (the blue one), and the card id it is packed under.
BACK_URL = "https://upload.wikimedia.org/wikipedia/en/0/0a/Riftbound_blue_card_back.png"
BACK_FILE = os.path.join(ART, "backs", "main.png")
BACK_ID = "back-main"
# The icons are a pack of their own in the same file: it is listed, and turned off, apart.
ICONS_FOLDER = "riftbound-icons.arts/"
ICONS_NOTICE = "Riftbound icons (c) Riot Games. Riot Games does not endorse or sponsor this project."
# The links pack: the only host its addresses may name (the client refuses any other).
LINK_HOST = "https://cmsassets.rgpub.io/"
LINKS_NOTICE = "Card art (c) Riot Games: no card image is in this pack, only where each is on Riot's own host. Riot Games does not endorse or sponsor this project."
NOTICE = "Card art (c) Riot Games. Private use only. Riot Games does not endorse or sponsor this project."


def download_extras():
	"""The glyphs and the card back that are not on disk yet."""
	os.makedirs(GLYPH_FILES, exist_ok=True)
	os.makedirs(os.path.dirname(BACK_FILE), exist_ok=True)
	vJobs = [(GLYPH_BASE + vName + ".svg", os.path.join(GLYPH_FILES, vName + ".svg")) for vName in GLYPHS]
	vJobs.append((BACK_URL, BACK_FILE))
	for vUrl, vPath in vJobs:
		if os.path.exists(vPath):
			continue
		try:
			vBody = get(vUrl)
		except Exception as vError:
			print(f"  error {vUrl}: {vError}", flush=True)
			continue
		artpack.put(vPath, vBody)
		time.sleep(0.2)


def color(value):
	"""An SVG color as `#RRGGBB` (the glyphs use hex colors and `white`)."""
	vValue = value.strip().lower()
	if vValue == "white":
		return "#FFFFFF"
	if vValue == "black":
		return "#000000"
	if re.fullmatch(r"#[0-9a-f]{6}", vValue):
		return vValue.upper()
	if re.fullmatch(r"#[0-9a-f]{3}", vValue):
		return "#" + "".join(vDigit * 2 for vDigit in vValue[1:]).upper()
	return None


def glyph(text):
	"""A glyph's shapes, in drawing order: each a path with a color or a linear gradient. Masks
	and clips are left out (they only hold the glyph inside its own square)."""
	vRoot = xml.etree.ElementTree.fromstring(text)
	vTag = lambda vNode: vNode.tag.rsplit("}", 1)[-1]
	vGradients = {}
	for vNode in vRoot.iter():
		if vTag(vNode) == "linearGradient":
			vGradients[vNode.get("id")] = {
				"from": [float(vNode.get("x1")), float(vNode.get("y1"))],
				"to": [float(vNode.get("x2")), float(vNode.get("y2"))],
				"stops": [[float(vStop.get("offset")), color(vStop.get("stop-color"))] for vStop in vNode],
			}
	vShapes = []

	def walk(node):
		for vNode in node:
			if vTag(vNode) in ("defs", "mask", "clipPath"):
				continue
			if vTag(vNode) == "path" and vNode.get("d"):
				vFill = vNode.get("fill", "")
				vUrl = re.fullmatch(r"url\(#(.+)\)", vFill)
				if vUrl and vUrl.group(1) in vGradients:
					vShapes.append({"d": vNode.get("d"), "gradient": vGradients[vUrl.group(1)]})
				elif color(vFill):
					vShapes.append({"d": vNode.get("d"), "fill": color(vFill)})
			walk(vNode)

	walk(vRoot)
	vBox = [float(vPart) for vPart in vRoot.get("viewBox", "0 0 24 24").split()]
	return {"size": vBox[2], "shapes": vShapes}


def recolored(image, kind):
	"""The blue back in another back's colors: `rune` (white, its lines blue-grey) or `dark`
	(black, its lines kept gold)."""
	vOut = Image.new("RGB", image.size)
	vFrom, vTo = image.load(), vOut.load()
	for vY in range(image.height):
		for vX in range(image.width):
			vRed, vGreen, vBlue = (vPart / 255 for vPart in vFrom[vX, vY])
			vHue, vSat, vValue = colorsys.rgb_to_hsv(vRed, vGreen, vBlue)
			vLine = 0.06 < vHue < 0.2 and vSat > 0.25
			if kind == "dark":
				vColor = (vRed, vGreen, vBlue) if vLine else colorsys.hsv_to_rgb(vHue, vSat * 0.15, vValue * 0.45)
			elif vLine:
				vColor = colorsys.hsv_to_rgb(0.58, 0.45, 0.25 + 0.45 * (1 - vValue))
			else:
				vColor = colorsys.hsv_to_rgb(0.58, 0.06, 1.0 - 0.21 * vValue)
			vTo[vX, vY] = tuple(int(max(0.0, min(1.0, vPart)) * 255) for vPart in vColor)
	return vOut


def glyphs():
	"""name -> (the glyph as shapes, its file's text), for the glyphs on disk."""
	vFound = {}
	for vName in GLYPHS:
		vPath = os.path.join(GLYPH_FILES, vName + ".svg")
		if not os.path.exists(vPath):
			continue
		with open(vPath, encoding="utf-8") as vFile:
			vText = vFile.read()
		try:
			vFound[vName] = (glyph(vText), vText)
		except Exception as vError:
			print(f"bad glyph {vName}: {vError}", file=sys.stderr)
	return vFound


# The menus' wall, as one picture: the card it is packed under, its columns and rows of
# unit art (the client's `card_wall`: cards 150 wide every 160, 900 high), and its scale.
# Small and not blurred: the client blurs it and repeats it.
WALL_ID = "wall"
WALL_COLUMNS = 16
WALL_ROWS = 6
WALL_SCALE = 0.4
CARD_RATIO = 0.716
# A unit card's picture, as shares of the card (the client's `art_window`).
ART_WINDOW = (0.1, 0.13, 0.9, 0.52)


def unit_ids():
	"""The ids of the card list's units, in its order."""
	vIds = []
	for vPath in sorted(glob.glob(os.path.join(ROOT, "games/riftbound/data/cards/*.yaml"))):
		vId = None
		with open(vPath, encoding="utf-8") as vFile:
			for vLine in vFile:
				vMatch = re.match(r"^- id: (\S+)", vLine)
				if vMatch:
					vId = vMatch.group(1)
				elif vId and re.match(r"^  type: Unit\s*$", vLine):
					vIds.append(vId)
	return vIds


def wall(images, entries):
	"""The wall's picture, as WebP: rows of unit art, every other row shifted, its columns
	wrapping so it repeats side by side. `images`: card id -> its packed image."""
	vPicks = [vId for vId in unit_ids() if vId in images and not entries[vId]["landscape"]]
	if not vPicks:
		return None
	vCardW, vCardH = 150.0, 150.0 / CARD_RATIO
	vStep, vPitch = vCardW + 10.0, vCardH + 10.0
	vWidth = round(WALL_COLUMNS * vStep * WALL_SCALE)
	vHeight = round(900 * WALL_SCALE)
	vSize = (round(vCardW * WALL_SCALE), round(vCardH * WALL_SCALE))
	vMask = Image.new("L", vSize, 0)
	ImageDraw.Draw(vMask).rounded_rectangle((0, 0, vSize[0] - 1, vSize[1] - 1), radius=round(10 * WALL_SCALE), fill=255)
	vTile = Image.new("RGBA", (vWidth, vHeight), (0, 0, 0, 0))
	for vRow in range(WALL_ROWS):
		for vColumn in range(WALL_COLUMNS):
			vId = vPicks[(vRow * 37 + vColumn * 101 + 13) % len(vPicks)]
			vCard = Image.open(io.BytesIO(images[vId])).convert("RGB")
			vBox = tuple(round(vShare * (vCard.width if vIndex % 2 == 0 else vCard.height)) for vIndex, vShare in enumerate(ART_WINDOW))
			vArt = ImageOps.fit(vCard.crop(vBox), vSize, Image.LANCZOS)
			vX = round((vColumn * vStep - (40 if vRow % 2 == 0 else 120)) * WALL_SCALE)
			vY = round((vRow * vPitch - 40) * WALL_SCALE)
			for vAt in (vX, vX + vWidth, vX - vWidth):
				vTile.paste(vArt, (vAt, vY), vMask)
	return artpack.webp(vTile), vTile.size


def art_root(names):
	"""The folder of the pack of card images among a zip's `names` (not the icons'), or none."""
	vRoots = sorted(vName.split("/")[0] + "/" for vName in names if vName.endswith(".arts/index.json"))
	return next((vRoot for vRoot in vRoots if vRoot != ICONS_FOLDER), None)


def embedded(pack, ids):
	"""The images of `ids` in the art pack `pack`: id -> bytes (those it has)."""
	vFound = {}
	with zipfile.ZipFile(pack) as vZip:
		vNames = set(vZip.namelist())
		vRoot = art_root(vNames)
		for vId in ids:
			vName = f"{vRoot}art/{vId}.webp"
			if vRoot and vName in vNames:
				vFound[vId] = vZip.read(vName)
	return vFound


def write_pack(out, entries, missing, image_of, tokens=None, icons=None, links=False):
	"""Writes the zipped art packs: the card images' (each card's image, `image_of(id)`; none for
	an entry with a `url`), then the icons' in a folder of its own (`ICONS_FOLDER`). `tokens`:
	token name -> card id of its image; `icons`: name -> (shapes, SVG text). `links`: the pack
	of addresses, under its own id."""
	vMore = {"missing": sorted(missing)}
	if tokens:
		vMore["tokens"] = dict(sorted(tokens.items()))
	vId = "riftbound-art-online" if links else "riftbound-art"
	vName = "Riftbound card art (online)" if links else "Riftbound card art"
	vPacks = [(
		artpack.manifest(vId, vName, "riftbound", LINKS_NOTICE if links else NOTICE, ["riftbound"]),
		artpack.index(entries, **vMore),
		{vEntry["file"]: image_of(vCard) for vCard, vEntry in sorted(entries.items()) if vEntry.get("file")},
	)]
	if icons:
		vSorted = sorted(icons.items())
		vPacks.append((
			artpack.manifest("riftbound-icons", "Riftbound icons", "riftbound", ICONS_NOTICE, ["riftbound"]),
			artpack.index({}, icons={vIcon: vGlyph for vIcon, (vGlyph, _) in vSorted}),
			{f"icons/{vIcon}.svg": vText for vIcon, (_, vText) in vSorted},
		))
	artpack.write(out, vPacks)


def recode(path, out):
	"""Rewrites a pack's JPEG images as WebP, its index pointing to them, its version today's."""
	vTemp = out + ".tmp"
	vBefore = os.path.getsize(path)
	vCount = 0
	with zipfile.ZipFile(path) as vOld, zipfile.ZipFile(vTemp, "w", zipfile.ZIP_STORED) as vNew:
		for vInfo in vOld.infolist():
			vName = vInfo.filename
			vBytes = vOld.read(vName)
			if vName.endswith((".jpg", ".jpeg")):
				vImage = Image.open(io.BytesIO(vBytes)).convert("RGB")
				vNew.writestr(vName.rsplit(".", 1)[0] + ".webp", artpack.webp(vImage))
				vCount += 1
			elif vName.endswith("manifest.json"):
				vManifest = json.loads(vBytes)
				vManifest["version"] = artpack.today()
				vNew.writestr(vName, artpack.quoted(vManifest), zipfile.ZIP_DEFLATED)
			elif vName.endswith("index.json"):
				vText = re.sub(r'(art/[^"\s,}]+)\.jpe?g', r"\1.webp", vBytes.decode("utf-8"))
				vNew.writestr(vName, vText, zipfile.ZIP_DEFLATED)
			else:
				vNew.writestr(vName, vBytes, zipfile.ZIP_DEFLATED)
	os.replace(vTemp, out)
	print(f"{out}: {vCount} images as WebP, {vBefore / 1e6:.1f} MB -> {os.path.getsize(out) / 1e6:.1f} MB")


def card_ids():
	"""Every card id of the card list, with its reprint ids."""
	vIds = []
	for vPath in sorted(glob.glob(os.path.join(ROOT, "games/riftbound/data/cards/*.yaml"))):
		with open(vPath, encoding="utf-8") as vFile:
			for vLine in vFile:
				vMatch = re.match(r"^- id: (\S+)", vLine)
				if vMatch:
					vIds.append(vMatch.group(1))
	return vIds


def catalog(path):
	"""printingKey -> artwork, English printings only."""
	vArt = {}
	for vPath in sorted(glob.glob(os.path.join(path, "set-*-en-v1.json.gz"))):
		vData = json.load(gzip.open(vPath))
		vCards = vData["cards"] if isinstance(vData, dict) else vData
		for vCard in vCards:
			vArtwork = vCard.get("artwork")
			if vArtwork and vCard.get("printingKey"):
				vArt.setdefault(vCard["printingKey"], vArtwork)
	return vArt


def get(url):
	return artpack.fetch(url, USER_AGENT, LARGEST)


def download_catalog(folder, update):
	"""The catalogue's English set files, unless already there (or `update`)."""
	if not update and glob.glob(os.path.join(folder, "set-*-en-v1.json.gz")):
		return
	os.makedirs(folder, exist_ok=True)
	vRelease = json.loads(get(CATALOG_RELEASE))
	vAssets = [a for a in vRelease["assets"] if re.fullmatch(r"set-.*-en-v1\.json\.gz", a["name"])]
	for vAsset in vAssets:
		artpack.put(os.path.join(folder, vAsset["name"]), get(vAsset["browser_download_url"]))
	print(f"catalogue: {len(vAssets)} sets in {folder}", flush=True)


def download_images(art, ids, caches):
	"""The largest rendition of every card that no cache has, into DOWNLOADS."""
	os.makedirs(DOWNLOADS, exist_ok=True)
	vJobs = []
	for vId in ids:
		vArtwork = art.get(vId) or {}
		# The largest rendition the catalogue has; a smaller one already cached does not do.
		vUrl = next((vArtwork[k] for k in RENDITIONS if vArtwork.get(k)), None)
		if not vUrl or urllib.parse.urlparse(vUrl).netloc not in IMAGE_HOSTS:
			continue
		vHash = hashlib.sha256(vUrl.encode()).hexdigest()
		if not any(os.path.exists(os.path.join(c, n)) for c in caches for n in (vHash, vHash + ".1")):
			vJobs.append(vUrl)
	if not vJobs:
		return

	def fetch(url):
		vPath = os.path.join(DOWNLOADS, hashlib.sha256(url.encode()).hexdigest())
		try:
			vBody = get(url)
		except Exception as vError:
			return 0, f"{url}: {vError}"
		artpack.put(vPath, vBody)
		return len(vBody), None

	print(f"downloading {len(vJobs)} images into {DOWNLOADS}", flush=True)
	vTotal, vErrors, vDone = 0, [], 0
	with concurrent.futures.ThreadPoolExecutor(max_workers=8) as vPool:
		for vSize, vError in vPool.map(fetch, vJobs):
			vDone += 1
			vTotal += vSize
			if vError:
				vErrors.append(vError)
			if vDone % 100 == 0:
				print(f"  {vDone}/{len(vJobs)} {vTotal / 1e6:.1f} MB", flush=True)
	print(f"downloaded {vDone - len(vErrors)} images, {vTotal / 1e6:.1f} MB, {len(vErrors)} errors", flush=True)
	for vError in vErrors[:10]:
		print("  error", vError, flush=True)


def find(artwork, caches):
	"""The bytes of the largest rendition found in the caches, and which one."""
	for vKey in RENDITIONS:
		vUrl = artwork.get(vKey)
		if not vUrl:
			continue
		vHash = hashlib.sha256(vUrl.encode()).hexdigest()
		for vCache in caches:
			for vName in (vHash, vHash + ".1"):
				vPath = os.path.join(vCache, vName)
				if os.path.exists(vPath):
					with open(vPath, "rb") as vFile:
						return vFile.read(), vKey
	return None, None


def static(pack, folder, art):
	"""Writes the images of the art pack `pack` under `folder`, each at the path of its
	address on Riot's host (`art`: the catalogue), and says how many."""
	vCount, vBytes, vSkipped = 0, 0, 0
	with zipfile.ZipFile(pack) as vZip:
		vNames = set(vZip.namelist())
		vRoot = art_root(vNames)
		if not vRoot:
			sys.exit(f"{pack}: not an art pack")
		for vId, vArtwork in sorted(art.items()):
			vLink = link(vArtwork, 720)
			vName = next((n for n in (f"{vRoot}art/{vId}.webp", f"{vRoot}art/{vId}.jpg") if n in vNames), None)
			if not vName:
				continue
			if not vLink:
				vSkipped += 1
				continue
			vPath = vLink["url"][len(LINK_HOST):].split("?")[0]
			vTarget = os.path.join(folder, *vPath.split("/"))
			os.makedirs(os.path.dirname(vTarget), exist_ok=True)
			vBody = vZip.read(vName)
			artpack.put(vTarget, vBody)
			vCount += 1
			vBytes += len(vBody)
	print(f"{folder}: {vCount} images, {vBytes / 1e6:.1f} MB" + (f", {vSkipped} with no address" if vSkipped else ""))
	if not vCount:
		sys.exit("no image written")


def link(artwork, long_side):
	"""The address of a card's image on Riot's host, asked as WebP with its long side at most
	`long_side` (the size is in the file's name: `...-744x1039.png`); None when the catalogue
	has it elsewhere."""
	vUrl = artwork.get("imageUrl") or ""
	vMatch = re.fullmatch(re.escape(LINK_HOST) + r"[A-Za-z0-9/_.-]+-(\d+)x(\d+)\.[a-z]+(\?[A-Za-z0-9=&_.-]*)?", vUrl)
	if not vMatch or ".." in vUrl:
		return None
	vWidth, vHeight = int(vMatch.group(1)), int(vMatch.group(2))
	vAsked = min(vWidth, round(vWidth * long_side / max(vWidth, vHeight)))
	vJoin = "&" if vMatch.group(3) else "?"
	return {
		"url": f"{vUrl}{vJoin}w={vAsked}&fm=webp&q={artpack.WEBP_QUALITY}",
		"landscape": vWidth > vHeight,
		"artist": artwork.get("artist"),
	}


def main():
	vParser = argparse.ArgumentParser()
	vParser.add_argument("--catalog")
	vParser.add_argument("--cache", action="append", default=[])
	vParser.add_argument("--out")
	vParser.add_argument("--links", action="store_true", help="a pack of image addresses, no card image in it")
	vParser.add_argument("--embed", default="", metavar="ID,ID", help="with --links: these images of the art pack (--pack) as files in the pack of addresses")
	vParser.add_argument("--height", type=int, default=720)
	vParser.add_argument("--offline", action="store_true", help="download nothing")
	vParser.add_argument("--update", action="store_true", help="download the catalogue again")
	vParser.add_argument("--recode")
	vParser.add_argument("--static", metavar="FOLDER", help="an art pack's images as files, at their paths on Riot's host")
	vParser.add_argument("--pack", default=os.path.join(ART, "riftbound-arts.axpak"))
	vArgs = vParser.parse_args()
	vArgs.out = vArgs.out or os.path.join(ART, "riftbound-links.axpak" if vArgs.links else "riftbound-arts.axpak")
	if vArgs.recode:
		recode(vArgs.recode, vArgs.out)
		return
	vCatalog = vArgs.catalog or DEFAULT_CATALOG
	if not vArgs.catalog and not vArgs.offline:
		download_catalog(vCatalog, vArgs.update)
	vArt = catalog(vCatalog)
	if not vArt:
		sys.exit(f"no catalogue in {vCatalog}")
	if vArgs.static:
		if not os.path.isfile(vArgs.pack):
			sys.exit(f"no art pack at {vArgs.pack}: python3 ax.py rift art")
		static(vArgs.pack, vArgs.static, vArt)
		return
	vIds = card_ids()
	# The token printings the card list does not have.
	vListed = set(vIds)
	vIds += [vId for vCandidates in TOKENS.values() for vId in vCandidates if vId not in vListed and vId in vArt]
	vCaches = [vCache for vCache in [DOWNLOADS, *vArgs.cache] if os.path.isdir(vCache)]
	if not vArgs.offline:
		if not vArgs.links:
			download_images(vArt, vIds, vCaches)
		download_extras()
		vCaches = [vCache for vCache in [DOWNLOADS, *vArgs.cache] if os.path.isdir(vCache)]
	vEntries = {}
	vMissing = []
	vRenditions = {}
	vImages = {}
	for vId in vIds:
		vArtwork = vArt.get(vId)
		if vArgs.links:
			vLink = link(vArtwork, vArgs.height) if vArtwork else None
			if vLink:
				vEntries[vId] = vLink
				vRenditions["link"] = vRenditions.get("link", 0) + 1
			else:
				vMissing.append(vId)
			continue
		vBytes, vRendition = find(vArtwork, vCaches) if vArtwork else (None, None)
		if vBytes is None:
			vMissing.append(vId)
			continue
		try:
			vImage = Image.open(io.BytesIO(vBytes)).convert("RGB")
		except Exception as vError:
			print(f"bad image {vId}: {vError}", file=sys.stderr)
			vMissing.append(vId)
			continue
		vLandscape = vImage.width > vImage.height
		vImage = artpack.fitted(vImage, vArgs.height)
		vFile = f"art/{vId}.webp"
		vImages[vId] = artpack.webp(vImage)
		vEntries[vId] = {
			"file": vFile,
			"width": vImage.width,
			"height": vImage.height,
			"landscape": vLandscape,
			"artist": vArtwork.get("artist"),
		}
		vRenditions[vRendition] = vRenditions.get(vRendition, 0) + 1
	# The menus' wall, one picture made of the units' art.
	vWall = wall(vImages, vEntries) if vImages else None
	if vWall:
		vImages[WALL_ID] = vWall[0]
		vEntries[WALL_ID] = {
			"file": f"art/{WALL_ID}.webp",
			"width": vWall[1][0],
			"height": vWall[1][1],
			"landscape": True,
			"artist": None,
		}
	# In a pack of addresses: the images asked for as files (a site that hosts the art).
	if vArgs.links and vArgs.embed:
		if not os.path.isfile(vArgs.pack):
			sys.exit(f"no art pack at {vArgs.pack}: python3 ax.py rift art")
		for vId, vBytes in embedded(vArgs.pack, vArgs.embed.split(",")).items():
			vImages[vId] = vBytes
			vEntries[vId] = {"file": f"art/{vId}.webp", "artist": (vEntries.get(vId) or {}).get("artist")}
	# The card back, packed as a card of its own.
	if os.path.exists(BACK_FILE):
		vImage = artpack.fitted(Image.open(BACK_FILE).convert("RGB"), vArgs.height)
		for vId, vBack in [(BACK_ID, vImage), ("back-rune", recolored(vImage, "rune")), ("back-dark", recolored(vImage, "dark"))]:
			vImages[vId] = artpack.webp(vBack)
			vEntries[vId] = {
				"file": f"art/{vId}.webp",
				"width": vBack.width,
				"height": vBack.height,
				"landscape": False,
				"artist": None,
			}
	vTokens = {}
	for vName, vCandidates in TOKENS.items():
		vId = next((vId for vId in vCandidates if vId in vEntries), None)
		if vId:
			vTokens[vName] = vId
	vIcons = glyphs()
	vMissing = [vId for vId in vMissing if vId in vListed]
	write_pack(vArgs.out, vEntries, vMissing, vImages.__getitem__, vTokens, vIcons, vArgs.links)
	vSize = os.path.getsize(vArgs.out) / 1e6
	print(f"{vArgs.out}: {len(vEntries)} cards, {len(vMissing)} missing, {vSize:.1f} MB")
	print(f"tokens: {len(vTokens)} of {len(TOKENS)}; icons: {len(vIcons)} of {len(GLYPHS)}; card back: {'yes' if BACK_ID in vEntries else 'no'}")
	print("renditions: " + ", ".join(f"{vKey} {vCount}" for vKey, vCount in sorted(vRenditions.items())))
	if vMissing:
		print("missing: " + " ".join(vMissing[:40]) + (" ..." if len(vMissing) > 40 else ""))


if __name__ == "__main__":
	main()
