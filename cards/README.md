# Riftbound card list

One YAML file per main set, oldest first: `ogn.yaml` (Origins), `ogs.yaml` (Origins: Proving
Grounds), `sfd.yaml` (Spiritforged), `unl.yaml` (Unleashed), `ven.yaml` (Vendetta), `rad.yaml`
(Radiance). This is the only card data the project reads (`arbiter-x-kernel-rift-printings`): the recognizer
builds the card pack (`packs/riftbound.cards`) from it.

Card names and text are (c) Riot Games and not under the project's MIT license (the README's
notices). They are loaded at runtime, never compiled in.

## What is in it

- One entry per card: the standard printing of the set where the card first appeared.
  Alternate arts, overnumbered and signed printings are left out. A card printed again in a
  later main set lists those printings in `reprints`.
- Promotional sets (OPP, PR, JDG) are left out: they only reprint main-set cards with other art.
- Tokens and runes are included when they have a type and English text.

## Format

```yaml
- id: sfd-009-221              # printing key of the first printing; the engine id is rb:<id>
  name: Serrated Dirk           # champions and legends: "Champion, Title"; starters: "... (Starter)"
  type: Gear                    # Unit | Spell | Gear | Legend | Battlefield | Rune
  also: [Gear]                  # optional: the other printed types ("Unit Gear": type Unit, also [Gear])
  supertype: Champion           # optional: Champion | Signature | Token | Basic
  domains: [Fury]               # Fury | Calm | Mind | Body | Chaos | Order | Colorless
  energy: 1                     # optional
  power: 1                      # optional, Power cost
  might: 3                      # optional, units only
  tags: [Noxus]                 # optional
  rarity: Common
  text: "[Equip] :rb_rune_fury: (...)"   # rules text; icons :rb_energy_1:, :rb_rune_fury:, :rb_might:, :rb_exhaust:
  equipment:                    # Equipment only: what the attached unit gets
    might: 2
    text: "[Assault 2] (+2 :rb_might: while I'm an attacker.)"
  reprints: [unl-010-219]       # optional
```

Lines of `text` are separated by `\n`. The Equipment's own rules stay in `text`; what it gives
the attached unit goes in `equipment`.

## Where it comes from

Generated from the tcgexplorer catalogue (`bitsycore/tcgexplorer-data`, release `riftbound-data`,
English set files), the one source of card data, built from Riot's card gallery and the official
Chinese card list. Do not edit these files by hand. A wrong card is an issue of the game: it
is fixed in the catalogue, then imported again:

```bash
mkdir -p /tmp/catalog && cd /tmp/catalog && gh release download riftbound-data \
    -R bitsycore/tcgexplorer-data -p 'set-*-en-v1.json.gz' --clobber && gunzip -f *.gz && cd -
python3 ax.py rift catalog /tmp/catalog games/riftbound/data/cards
```

Then rebuild the card pack and check that no card was lost (`python3 ax.py verify`, and the game's `CLAUDE.md`, "Verification").

Left out by the import: entries without a type (the Spiritforged and Unleashed runes, which
reprint the Origins ones; the Buff and XP Tracker tokens) and entries without English text (some
tokens printed only in Chinese).
