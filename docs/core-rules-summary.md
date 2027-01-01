# Riftbound Core Rules: Engine-Oriented Summary

> Audience: whoever works on the rules engine. Read the rules themselves online: [RULES.md](RULES.md).
> Purpose: a citable digest of the official Riftbound Core Rules, "Last Updated: 2026-10-09", organized around what an engine has to model.
> Rule numbers are kept so they can be cited in code comments and test names (for example `// CR 323.4`).
> The rules and the quotes from them are (c) Riot Games ([README](../README.md#notices)).

---

## 0. Version and conventions

### 0.1 Source

Riot's Core Rules PDF of 2026-10-09. The text at <https://riftbound.gg/rules/core-rules/> is word for word the same. That site's glossary is older (2026-07-16) and paraphrased: it has no entry for XP, and its *Deploy* leaves out that the gear may go to any battlefield, is not recalled in cleanups and can be moved (830.1.b).

### 0.2 Rule numbering scheme

- Numbers are hierarchical: `NNN.` is a top-level rule, then `NNN.n.`, `NNN.n.x.`, `NNN.n.x.n.`, `NNN.n.x.n.y.` (for example `355.10.a.1.`, `383.2.c.3.a.`). Letter and number levels alternate.
- Section headings are themselves numbered rules (for example `318. Cleanups`, and the "body" starts at `319.`). **The numbers are not contiguous.** There are gaps such as 056→100, 104→105, 191→193, 491→649, 652→700, 832 (end). Treat a rule number as an opaque identifier, not an index.
- Top-level blocks:
  - `000–056` Golden and Silver Rules
  - `100–206` Game Concepts (deck construction, zones, objects, card types, control, winning, locations, costs)
  - `300–482` Playing the Game (turn, states, priority/focus, phases, cleanups, chain, showdowns, playing cards, abilities, game actions, movement, combat, scoring, layers)
  - `483–491` Modes of Play
  - `649–652` Conceding
  - `700–767` Additional Rules (buffs, Mighty, bonus damage, attachment, inactive, dependent keywords, XP, additional turns, special terms, counters, new choices, untargetability, naming, ignoring)
  - `800–832` Keywords
- Some numbered items are **ordered task lists** written as "1.", "2.", "3a." inside a rule (for example Cleanup 323.1–323.13 and the Combat steps). The step labels such as "3c" and "3d" are referenced elsewhere (for example 424.1.a.2 "step 3d of the end of turn cleanup"). Engine step enums should preserve these labels.
- Shorthand symbols used in rules and card text (135.2.e):
  - `[E]` is the exhaust cost (older docs used `[T]`).
  - `[M]` is Might (older docs used `[S]`).
  - `[R]` Fury, `[G]` Calm, `[B]` Mind, `[O]` Body, `[P]` Chaos, `[Y]` Order (134.2).
  - `[A]` is power of any domain.
  - `[C]` is power of the card's own domain. On a domainless card it is processed as `[A]`. On a multi-domain card, any one of its domains (135.2.e.6).
  - `[N]` (numeral) is Energy.
  - `[>]` binds a keyword to the following ability. The keyword is either dependent (Legion/Level/Empowered), a keyword trigger (Deathknell), or permissive (Action/Reaction) (135.2.e.7).

### 0.3 Meta-rules (000 block)

| Rule | Content | Engine implication |
|---|---|---|
| 001/002 Golden Rule | Card text supersedes rules text when they fundamentally contradict. | Card scripts must be able to override default rules hooks. |
| 051 Silver Rule | Card terminology is interpreted by these rules, not as rules text. | — |
| 052 | In card effects, "card" = "Main Deck card". Runes, legends, and battlefields are **not** "cards" when executing effects, but are cards for rules purposes. | A predicate `is_card_for_effects()` excludes runes, legends, and battlefields. Tokens are never cards (185). |
| 053 | Self-reference: units and legends say "I/me", gear and spells say "this", battlefields say "here". The card name is also shorthand for self. | Parser/scripting concern. |
| 054 "Can't beats Can" | Prohibitions override permissions (054.1). "Only" restricts to exactly the listed circumstances (054.2). | Evaluate restrictions after permissions; a restriction always wins. |
| 055 | Do as much as you can; ignore impossible instructions. If all are impossible, the card is still played and resolved, with no effect (055.1). | Instruction execution is best-effort, never aborts the whole effect. |
| 056 | A card can never go into another player's non-board zone (Main Deck, Rune Deck, Trash, Hand, Champion Zone, Banishment). It goes to the owner's corresponding zone instead. | Zone moves to non-board zones are always redirected to the owner. |

---

## 1. Game objects, card types, characteristics

### 1.1 What is a Game Object (119–124)

- A Game Object is anything that can produce game effects or be a prerequisite for game actions (120).
- Game objects include (123):
  - Main Deck cards in any zone
  - runes in any zone
  - legends
  - battlefields
  - tokens in any zone
  - abilities on the chain
  - counters and status markers
- **Identity rule (124):** an object that changes zones **to or from a non-board zone** becomes a **new object**. All temporary modifications stop being tracked: damage cleared, counters removed, granted keywords lost, statuses cleared (124.1). Moves between board locations (base ↔ battlefield) do **not** create a new object.
  - Engine: allocate a new `ObjectId` on every board↔non-board or non-board↔non-board transition. Keep a `previous_id` link for "look back" (359.3.e.13) and for Deathknell info capture.
- Statuses (non-exhaustive, 124.2): Attached, Attacking, Buffed, Banished, Controlled, Defending, Empowered, Equipped, Exhausted, Facedown, Readied, Replaced, Revealed, Stunned, plus applied layer effects.

### 1.2 Card anatomy / characteristics (125–139)

| Characteristic | Rule | Notes |
|---|---|---|
| Owner | 127 | The player who brought the card into the game (legend, battlefields, Main Deck, Rune Deck) or who **created** it. Legal ownership is irrelevant. |
| Cost | 131 | Energy cost is the numeral. Power cost is the domain symbols listed vertically, which may be absent. Tokens have no cost and are treated as 0 (185.3.a.1), but can have a cost appended by layer effects (for example a copy). |
| Name | 132 | Same name across languages. The full name is "Short Name, Subtitle" (132.4). "Kai'Sa, Evolutionary" ≠ "Kai'Sa, Survivor". |
| Categories | 133 | Card type(s), supertypes (Champion, Signature), tags. "Unit", "gear", and "rune" refer to the board by default; "spell" refers to the chain; other zones must be stated (133.3.a, 355.9.a). |
| Domain | 134 | Six domains: Fury R red, Calm G green, Mind B blue, Body O orange, Chaos P purple, Order Y yellow. A card may have 0..n domains. |
| Rules Text | 135 | Abilities, instructions, keywords, reminder text (non-functional, 135.2.d.3), symbols. Inactive while the card is attached; granted/appended text stays active (135.4). |
| Effect Text | 136 | A separate box, **inactive unless the card is Attached**. When attached, it is appended to the Top-Most card's rules text. "this" in effect text refers to the attached card (136.2.d). |
| Might Bonus | 137 | "+N" in the lower right. Applies to the card it is attached to. Ignored if that card has no Might. |
| Might | 143.2 | Units only. Three forms: **Printed**, **Base** (changed in the trait layer), **Effective** (arithmetic layer; this is what "Might" means). |
| Flavor text, illustration | 138–139 | No gameplay meaning. |
| Tags | 133.8, 143.1 | No inherent meaning. "Champion Tags" link legends, champion units, and signature cards. The full tag list is in 763.1 (useful for a closed enum when "naming a tag"). |

Instructions (135.2.b):
- Imperative verbs. An instruction is a game action plus its complement (performers, objects, condition, duration).
- A leading conditional applies to **all** following instructions in the same sentence (135.2.b.5.b).
- Trigger conditions and replacement predicates are not instructions (135.2.b.6).
- Instructions checking actions done during finalization ("if you paid…", "if you played this from hand") check whether the action happened, **not who did it**. This survives control changes (135.2.b.7).

### 1.3 Card types

#### Units (140–146)
- Board objects located at a base or a battlefield. Public. Can be killed (141).
- In the trash they keep the unit type, but board-targeting effects can't affect them (141.1.b).
- **Damage (142):**
  - Marked per unit; not an object.
  - "Marked by" the player responsible for the Deal action (142.3.a).
  - **Lethal damage** is a non-zero amount ≥ Might (142.4.b). A 0-Might unit needs ≥1 damage. Some effects alter lethal thresholds (for example Elder Dragon: "any amount of your damage is enough").
- **Negative Might** is treated as 0 when referenced and when summing combat damage, but the actual value is kept for arithmetic (143.2.c).
- Damage is healed at **end of each turn** and in **Combat Cleanup** (143.3.b).
- **Units enter exhausted** (143.4), unless Accelerate or "enters ready" applies.
- Units can't be attached. A non-unit that becomes a unit detaches (143.5).
- **Standard Move** is an inherent discretionary action (144). See §6.1.
- Unit activated abilities: the controller's Main Phase, Open State, **not during a Showdown** (unless they have Action/Reaction) (145.2).

#### Gear (147–152)
- **Enters ready** (149.1).
- Played only to a base unless an effect says otherwise (148.1.a.1, 149.2), for example Hidden (811.1.d.1.a) or Deploy (830).
- **Corrective recall:** unattached non-unit gear at a battlefield or in another player's base during a cleanup is recalled to its controller's base (149.3, cleanup step 5). Gear with Deploy is exempt.
- **Equipment** is gear with the Equipment tag. It has effect text and a Might Bonus, and may have Equip or Quick-Draw (150).
- Gear activated abilities: same timing as units (151.2).

#### Spells (153–159)
- Played in an Open State, outside Showdowns, on the controller's turn by default (155).
- Controlled by whoever played them. They resolve top to bottom, then go to the **owner's** trash (156–158).
- Later replacement effects in the same spell can alter earlier parts (158.2).
- **While a chain item resolves, nothing else finalizes or resolves.** The spell finishes entirely before newly added chain items or tasks are handled (158.3).
- Action and Reaction on spells are intrinsic timing properties (159).

#### Runes (160–168)
- Rune Deck cards (exactly 12). Not Main Deck cards and **not permanents**, but they stay on the board (161.1).
- Recycled to the Rune Deck (161.2.b).
- They produce **Energy** (domainless, typeless) and **Power** (has a domain; "universal" power pays any domain) (163).
- **Basic runes** (164): Fury/Calm/Mind/Body/Chaos/Order Rune. Each has:
  - `[Reaction][>] [E]: Add [1].`
  - `[Reaction][>] Recycle this: Add [C].` (power of the rune's domain)

#### Battlefields (169–172)
- Game objects owned by a player, set up at game start, never played, never killed, never moved (170).
- They are **locations** and also objects at that location (199.1).
- Can be targeted. Can have passive, triggered, and activated abilities.
- States:
  - "occupied" means a unit is present.
  - "uncontrolled" means no controller.
  - "open" means unoccupied **and** uncontrolled (170.11).
- Not permanents (171). The count is set by mode of play (172).

#### Legends (173–176)
- Game objects in the Legend Zone. Not played, not killed, not moved. Not permanents.
- May have domains. The **Champion Legend** defines Domain Identity (176.1).
- Legends can be **created** during play; they enter ready unless specified otherwise (174.2.b).

#### Multiple types (177–178)
- An object with several types has all properties and permissions, except where they are mutually exclusive.
- If it is a **Unit**, it has Might, can be damaged, enters exhausted, can be played to any valid unit location, is **not** recalled from a battlefield in cleanup step 5, and has the Standard Move.
- If it is a **Rune**, it recycles to the Rune Deck (178.1.a).
- It can be affected by effects for any of its types (for example "kill all gear" kills a gear-unit) (178.3).

#### Tokens (179–187)
- Created by effects. Owner = the player who controlled the creating effect (183). Controller = the controller of the creating spell or ability, unless specified otherwise (182).
- **Not cards.** They can never become cards and cards can never become tokens (185.1).
- They can be "played" by their owner following the normal play steps plus any modifications from the creating effect (185.2.a).
- No cost (treated as 0) and no domains, unless appended by layers (185.3).
- Exist only on the board or the chain. If put into any other non-board zone, they **cease to exist immediately after arriving** (186.1). They still "arrive", so "dies" triggers can see them.
- Recycle destination is inherited from type: rune tokens go to the Rune Deck; unit, gear, and spell tokens go to the Main Deck (and then vanish). Battlefield and legend tokens can't be recycled (185.2.e).
- **Predefined tokens (187):**

| Token | Type | Might | Tags/abilities |
|---|---|---|---|
| Recruit | unit | 1 | Recruit tag |
| Sprite | unit | 3 | Fae tag, Temporary |
| Sand Soldier | unit | 2 | Shurima tag |
| Mech | unit | 3 | Mech tag |
| Gold | gear | — | `[Reaction][>] Kill this, [E]: [Add] [A].` |
| Reflection | unit | 0 | (used with copy effects) |
| Bird | unit | 1 | Bird tag, Deflect |
| Brush | battlefield | — | "Bird, Cat, Dog, Poro, and Ivern units here have +1 [M]"; "When you score here, you may replace this with the battlefield it replaced." |
| Baron Pit | battlefield | — | "Units can move here from anywhere." |
| Tentacle | unit | 1 | Bilgewater tag |
| Shadow Clone | unit | 0 | "When I attack, you may banish a unit from your trash. If you do, give me [Assault 4] this turn." |
| Bomb | gear | — | [Deploy]; "[Deathknell][>] Deal 2 to an enemy unit here and kill all other Bombs you control here." |

All predefined tokens are domainless.

### 1.4 Control (188–192)

- **Battlefield control (190):**
  - Binary: controlled by one player, or by no one.
  - Established by having units there at the end of a Showdown or Combat after Contested was applied (190.4).
  - Kept outside combat as long as the controller has units there (190.4.a).
  - Can't change during an ongoing combat or showdown except by those steps (190.4.b).
  - Lost in the next cleanup if the player has no units there, the turn is Open, and no showdown or combat is ongoing there (190.4.c, cleanup step 4).
- **Contested (190.3):** a temporary status applied when a unit whose controller does **not** control the battlefield moves there, is played there, or changes controller while there, and the battlefield is not already Contested.
  - It records **which player applied it**.
  - Once a showdown or combat begins there, it stays Contested until control is (re)established.
  - It is removed in cleanup if the applying player has no units there and no showdown or combat is ongoing.
  - **Game effects cannot reference Contested** (190.3.d).
- **Battlefield abilities (190.6):**
  - Controlled by the battlefield's controller.
  - If the battlefield is uncontrolled, the **Turn Player** handles them, makes choices, and is treated as controller.
  - If the ability names a specific chooser ("a player who plays a spell… they may"), that player controls it.
  - "You" on a battlefield with no controller refers to no one, and such instructions are ignored (190.6.d).
- **Everything else (191):**
  - You control your Champion Legend.
  - Whoever plays, hides, or creates an object controls it.
  - Spell controllers choose targets and modes and pay costs.
  - Permanents and runes get their controller as they enter the board.
- **Ability controller (191.5):**
  - Defaults to the controller of the ability's source.
  - If the source is in a non-board zone, it is the source's **owner**.
  - If the ability lets other players activate it, the activator controls it.
  - **A later change of the source's controller does not change the controller of an ability already on the chain** (191.5.b).

### 1.5 Locations (197–200)

- Locations are the bases and battlefields. Permanents and runes have a Location characteristic.
- Facedown zones, the Legend Zone, and the Champion Zone are **not** locations (107.3.e, 107.4.b).

---

## 2. Zones and visibility

### 2.1 Zone list (105–109)

**The Board** (107):

| Zone | Per player? | Location? | Contents | Visibility |
|---|---|---|---|---|
| Base | yes | yes | Permanents and runes the player controls, plus permanents attached to them (even if differently controlled) | Public (107.1.d) |
| Battlefield Zone | shared | each battlefield is a location | Battlefields and permanents at them | Public (107.2.c) |
| Facedown Zone | one per battlefield | **no** | Max 1 card by default; occupancy may change. If it decreases, the controller trashes the excess (107.3.b.2). | Zone is public; **facedown card is Private** to the controller of the card (107.3.f, 128.4) |
| Legend Zone | yes | no | Champion Legend (immovable); other created legends may be added and removed, existing only here or in Banishment (107.4.d) | Public |

Facedown zone rules:
- A card can be in a battlefield's facedown zone **only if its controller controls that battlefield** (107.3.c).
- If control is lost, the facedown card is removed (to the owner's trash) in the next cleanup (107.3.d, 323.6.a).

**Non-Board zones** (108):

| Zone | Per player? | Ordered? | Visibility |
|---|---|---|---|
| The Chain | shared, exists only while non-empty | ordered (stack) | Public (108.1.b) |
| Trash | yes | unordered | Public (108.2.d) |
| Champion Zone | yes | — (≤1 card) | Public (108.3.e) |
| Main Deck | yes | ordered | **Count public** (108.4.d); **order and contents Secret** (108.4.e) |
| Rune Deck | yes | ordered | Order Secret (108.5.d). The count is not explicitly declared public. See ambiguities. |
| Banishment | yes | unordered | Public (108.6.e) |
| Hand | yes | unordered | **Contents Private** (owner only) (108.7.c); **count public** (108.7.e) |

Notes:
- Champion Zone: the Chosen Champion can be played from here as normal (108.3.d). It can only be "returned" here if the zone is empty (108.3.c.1). Buffs are not kept here (705.1).
- Hand: it can be targeted as a zone (108.7.f).
- Banishment: used both for "hard to recover" exile and as a **temporary holding space** during effect processing (108.6.c).

### 2.2 Privacy levels (128–130)

- **Secret (128.3):** no player may look. This covers deck contents and order and rune deck order.
- **Private (128.4):** only the **controller** of a board card, or the **owner** of a card in any other zone, may look.
  - Hand cards: the owner sees them.
  - Facedown cards: the **controller** sees them, regardless of owner.
- **Public (128.5):** everyone sees it.
- A card's privacy equals its zone's privacy unless its state says otherwise (128.2.a).
- **All game objects in the play area and their state are public** (109). This includes buffed, exhausted, and other states.
- **128.6 (engine-critical):** a player **cannot be compelled** to act on secret or private cards when the instruction specifies a type or quality of card. They may ignore such an instruction even if they could comply. Ignored instructions are deemed **impossible**.
  - Example: "Play a unit from your hand, ignoring its costs" is effectively optional.
  - Engine: this gives the player a "decline" option the opponent cannot verify.
- Back sides come in three patterns: Main Deck; Rune Deck; Battlefield + Legend (129.2). A **facedown** card on the board shows its back and its front is Private (129.4).
- Face-up cards are public even if obscured in a pile (130.6).
- **Revealing (425):** a temporary state that presents a card to all players. The card stays in its zone (a card revealed from the top of the deck is still the top card).
  - Duration: as specified, or until the instructing spell or ability finishes resolving (425.1.a.3).
  - Voluntarily **showing** private info is allowed at any time but is **not** a reveal and triggers nothing (425.2.b).
- **Facedown card changing zones, or game end:** its owner reveals it to all (422.4).
- **XP** totals are public (729.2).

### 2.3 Zone-change mechanics relevant to visibility

- A card being looked at or revealed is still in its zone of origin (432.1.c.1 reminder, 425.1.a.2).
- Replacement effects of an object in a **secret** zone apply *simultaneously* with the event rather than before it, because the object isn't known until then (370.1.c.1). Example: Nocturne "as you look at or reveal me…".
- Triggered abilities of cards outside the board "rely on the Information Level of the zone they are in" and self-describe their zone (385).

---

## 3. Deck construction and setup

### 3.1 Deck construction (101–103, 825)

A player's "deck" consists of a Main Deck, a Rune Deck, a Champion Legend, and N battlefields (103). Game modes or cards may add build-time choices (103.1). Example: an additional Chosen Champion in some game mode, which then also adds its domain to the identity.

- **Champion Legend (103.2):** exactly 1. It goes to the Legend Zone. Its domains define the **Domain Identity**:
  - A single-domain card is allowed if its domain is in the identity.
  - A multi-domain card is allowed only if **all** of its domains are in the identity.
  - A domainless card is always allowed.
  - Effects may let you add off-identity cards, which then count as in-identity (103.2.b.6).
- **Main Deck (103.3):** **at least 40 cards**, including a **Chosen Champion**. My reading: the Chosen Champion counts toward the 40 ("A Main Deck of at least 40 cards: A Chosen Champion Unit, as well as Units, Gear, and Spells").
  - **Chosen Champion (103.3.a):** a *champion unit* (Champion supertype) whose champion tag matches the legend's tag. Signature units can't fill this slot. It starts in the Champion Zone. **Any champion unit with the same name** counts as your Chosen Champion anywhere (hand, deck, trash, board).
  - **Max 3 copies per name**, including the Chosen Champion (103.3.b).
  - **Signature cards:** at most **3 total** (regardless of name), all with the legend's champion tag. Signature cards are not champion units (103.3.d).
  - **Unique:** at most 1 copy of that name. A Unique Signature card still counts toward the 3-signature total (825.3).
  - Format legality applies (103.3.e).
- **Rune Deck (103.4):** **exactly 12** rune cards within the Domain Identity. Shuffled and kept separate.
- **Battlefields (103.5):** the count is set by mode (all sanctioned modes: **3 per player**). They are subject to Domain Identity "if applicable". **No duplicate names** when more than one is required.

### 3.2 Setup sequence (110–118)

1. Each player puts their Champion Legend in the Legend Zone (111).
2. Each player puts their Chosen Champion in the Champion Zone (112).
3. Each player sets aside their battlefields. Mode of play dictates how they enter the Battlefield Zone (113, 487–491).
4. Each player shuffles the Main Deck and Rune Deck separately and places them (114).
5. **Determine turn order** by any fair random method (115).
   - The mode specifies the First Player. Otherwise seating goes clockwise from the First Player.
   - Turn order is a looping queue (115.1.c).
   - Mode-specific first-turn adjustments apply (115.2).
6. **Each player draws 4** (116).
7. **Mulligan, in turn order** (117):
   - Choose up to **2** cards and set them aside.
   - Draw that many.
   - **Recycle** the set-aside cards (to the bottom of the Main Deck, in random order when 2 are recycled; 417.5).
8. The First Player takes their first turn (118).

Mode-dependent setup is summarized in §10.3 (battlefield selection: random or chosen; first-player battlefields removed in 4-player modes; extra rune for the last player; first player skips their first draw in 3- and 4-player modes).

### 3.3 Scoring target

- **Victory Score: 8 by default** (194.3). It is **11 in 2v2** (491.3). Modes or cards can change it.
- Win check: in a cleanup, a player with points ≥ Victory Score **and strictly more points than every other player** wins (194.2, 323.1). If tied above the target, play continues (194.2.b).
- Points can't go below 0. Losing points at 0 does nothing and doesn't trigger "lose points" effects (194.4).

---

## 4. Turn structure

### 4.1 General principles (301–306)

- Phases are rigid. Actions within them can be done in any order unless specified (303).
- **Game actions are performed one at a time and completely; never truly simultaneously** (303.1–303.2).
  - If several actions, effects, or triggers are activated simultaneously, **turn order starting from the Turn Player** sequences them (303.2.a). This is the APNAP-like rule.
- When the chain is empty and the Turn Player can't or won't take discretionary actions, the current phase or step ends (305).
- **Discretionary vs Limited actions (411):**
  - *Discretionary* actions are taken at will by the player with priority, during their turn in a Neutral Open State (subject to timing permissions). Examples: play a card, Standard Move, Hide, activate abilities.
  - *Limited* actions happen only when instructed by an effect or turn procedure. Examples: draw, exhaust, ready, recycle, deal, heal, move (non-standard), discard, stun, reveal, counter, buff, banish, kill, add, channel, burn out, double, swap, attach, detach, predict, prevent, replace, create, burn, empower, disempower, skip, pay, copy.
- A player may only act on their own turn unless specified (410).

### 4.2 Turn phases (314–317)

| Phase / Step | Rule | What happens | Automatic or decision |
|---|---|---|---|
| **Start of Turn — Awaken Phase** | 315.1 | Task: Turn Player **readies all game objects they control** that can be readied (units, gear, runes, legends…). | Automatic |
| **Beginning Phase — Beginning Step** | 315.2.a | "At the start of Beginning Phase" effects happen. **Temporary** triggers here ("start of Beginning Phase, before scoring", 816.1.b). | Triggers go on the chain; players may respond with Reactions (closed state) |
| **Beginning Phase — Scoring Step** | 315.2.b | Task: Turn Player **Holds all battlefields they control** → each Hold scores (gain 1 point, no final-point restriction; see §6.6) and triggers Hold effects. 2v2: battlefields controlled by a teammate at this moment are disqualified for that team this turn. | Automatic; Hold triggers → chain |
| **Channel Phase** | 315.3 | Task: Turn Player **channels 2 runes** from the top of the Rune Deck (ready by default, 431.2.a), or as many as possible. Mode adjustments: an extra rune for the second/last player on their first turn. | Automatic |
| **Draw Phase** | 315.4 | Task: Turn Player **draws 1**. If the Main Deck is empty, **Burn Out** first, then still draw 1. Mode adjustment: the first player skips their first draw in FFA3/FFA4/2v2. | Automatic |
| **Main Phase** | 316 | On entry, tasks in order: (1) **every player's Rune Pool empties**; (2) "start of Main Phase" effects. Then an unstructured Neutral Open state where the Turn Player has priority and takes any number of discretionary actions. Combats and showdowns arise from those actions. The turn player **declares end of turn** to leave (316.9). | Player decisions |
| **Ending Phase — Ending Step** | 317.1 | "At end of turn" / "at the end of this turn" effects trigger. | Triggers → chain |
| **Ending Phase — Expiration Step** | 317.2 | Invoke an **Ending Special Cleanup** (a normal cleanup plus inserted steps): **3c** Heal all units; **3d** all "this turn" effects expire simultaneously (and stuns end, 424.1.a.2); **3e** every player's Rune Pool empties. Then: **if any items underwent the FEPR process, return to the start of the Expiration Step** (317.2.f). Loop until a pass of the Expiration Step involves no chain activity. | Automatic (with possible triggers) |
| Turn passes | 317.3 | The next queued player (including Additional Turns, 734–738) becomes Turn Player. | Automatic |

Notes:
- There is no explicit "hand size" limit or discard-to-size step anywhere in the document.
- Phase transitions themselves make a cleanup outstanding (319.2).
- Outside the Main Phase, when no tasks or chain items are pending, the game proceeds automatically to the next step (335). Priority exists in other phases only while a chain exists (312.2.c/d).
- "At end of turn" delayed effects created after the Ending Step began are not generated (359.3.e.16). Example: conquering Targon's Peak during the Ending Phase creates no delayed trigger. Hostile Takeover played during the Ending Phase never returns the unit.

### 4.3 States of the turn (307–310)

Two independent axes:
- **Neutral vs Showdown:** Showdown if a showdown or combat is in progress (308).
- **Open vs Closed:** Closed if a chain exists (309).

This gives four states (310):

| State | Who may act, by default |
|---|---|
| **Neutral Open** | Only the Turn Player, with priority during their Main Phase: anything normally timed (cards, abilities, Standard Move, Hide). In 2v2, teammates may act when invited by the Turn Player's priority (316.5.b.1, 491.8.a). |
| **Neutral Closed** | Only **Reaction** cards and abilities (309.1.a), by the player with priority. |
| **Showdown Open** | The player with **Focus** (who has priority) may play **Action or Reaction** cards and abilities (308.1.a), or pass. |
| **Showdown Closed** | Only **Reaction**, by the player with priority. |

Timing legality is checked in the "Check legality" step (358.4):
- If the card itself closed the state during a Showdown, it needs Action or Reaction.
- If the state was already closed, it needs Reaction.

### 4.4 Priority and Focus (311–313)

- **Priority** (312): at most one player has it. It is the exclusive right to take discretionary actions. Limited actions and choices for them happen regardless of priority (312.1.b.1).
- A player **receives priority** (312.2):
  - a. in Neutral Open during their Main Phase;
  - b. in Showdown state when they gain Focus;
  - c. in Closed state when all pending items are finalized and they control the **next (newest) chain item**;
  - d. in Closed state when they are next in turn order after the priority holder passes.
- **Focus** (313): at most one player. It is permission to act in Showdown Open. Gaining Focus also gains Priority. **Passing priority keeps Focus** (313.3). There is no Focus in Neutral state.
- Who gets Focus:
  - When a showdown begins, Focus goes to the player who **applied Contested** (345).
  - In combat, that is the **attacker** (466.2.c.1.a). If a showdown was already ongoing when combat opens, the current Focus holder keeps it (466.2.c.1.b).
- Focus passing:
  - When a chain started by a **played card or activated ability** during a showdown fully resolves, **Focus passes to the next player in turn order**, who gains Focus and Priority (340.2.a, 346, 347.1.b).
  - **Exception:** if the chain was opened by a **triggered ability** or an **Add** ability, Focus does not pass (346.1). Example: the combat chain of attack/defend triggers.
- Showdown end: the player with Focus either plays or activates something legally timed, or **passes**. If **all players pass Focus once in sequence** without acting, the showdown ends (347.2.a, 348).

### 4.5 Tasks, the HOT FEPR loop, and the chain (325–340)

**Task** (333): a mandatory procedure such as a cleanup, start-of-turn actions, combat steps, or end-of-turn actions.

**HOT FEPR** (334): **H**andle **O**utstanding **T**asks; then **F**inalize, **E**xecute, **P**ass, **R**esolve.
- While handling tasks, chain items may be added but wait until tasks finish (334.1).
- If new tasks arise during FEPR, finish the current step, then pause and do the tasks (334.2.a).

Idle condition (335):
- No tasks, no pending items, no showdown or combat, and it is the Main Phase → the Turn Player gets priority.
- Same but another phase → advance to the next step.
- No tasks and no pending items, but a showdown is ongoing → the Focus player gets priority.

The steps:

1. **Finalize (337):**
   - The controller of the **oldest pending item** completes its play steps (choices → cost → pay → legality) until it is finalized or leaves the chain.
   - Finalizing does **not** pass priority.
   - Items are finalized in the order they were appended.
   - If the finalized item is a **unit, gear, or Add ability, it resolves immediately** (go to Resolve).
   - If more items are pending, repeat.
   - Otherwise the **controller of the next item on the chain gains priority** → Execute.
2. **Execute (338):** the player with priority either:
   - plays a legally timed card or activated ability (in a closed state that means Reaction). It becomes pending → back to Finalize; or
   - **passes** priority to the next player in turn order → Pass.
3. **Pass (339):** if **all players passed in sequence** without adding anything → Resolve. Otherwise the next player gets priority → Execute.
4. **Resolve (340):**
   - The **newest finalized item** resolves fully (LIFO).
   - If the chain is now empty → Open state. During a showdown, Focus passes unless the chain was trigger- or Add-initiated.
   - If items are pending → Finalize.
   - Otherwise the **controller of the newest item** gains priority → Execute.

Chain facts:
- Only one chain exists at a time. Anything played while a chain exists joins it (330).
- The chain is a non-board zone (328).
- Moving a card to the chain closes the state (354.1).
- Activated and triggered abilities create closed states even without a card (377.3.a.1, 402.1).

Engine model:
- `Chain = Vec<ChainItem{state: Pending|Finalized, controller, kind: Card|Token|Ability, …}>`.
- Finalize oldest-pending-first (FIFO).
- Resolve newest-finalized-first (LIFO).
- Units, gear, and Add abilities resolve the moment they finalize and never sit on the chain awaiting passes.

### 4.6 Cleanups: state-based checks (318–324)

A cleanup becomes an outstanding task (319):
- after the game moves between Open and Closed;
- after a phase transition (unless specified otherwise);
- after a pending item is added to the chain;
- after an item is finalized;
- after a chain item is removed for any reason;
- after objects enter or leave the board;
- after any object's status changes;
- after a Move completes.

Constraints:
- **No finalizing or resolving during a cleanup.** New pending items may be added, but priority and focus are not passed (320).
- **No cleanup during resolution.** It is queued (321).
- If an event during a cleanup qualifies for another cleanup, run another one afterward. Repeat until a cleanup produces no change (322).

**Cleanup steps, in order (323):**

1. **Win check:** a player with points ≥ Victory Score and more than every opponent wins.
2. **Combat designations** (if a combat is in progress):
   - Units at the combat battlefield without a designation gain their controller's designation.
   - Units with the opposite designation from their controller swap to the controller's designation.
   - Units elsewhere with Attacker or Defender lose it.
3. **Handle outstanding board state.**
   - **3a.** All units with **lethal damage** are killed (to the owner's trash).
   - *(Special cleanups insert 3c, 3d, 3e here. There is no 3b in this version.)*
4. Players **lose control** of battlefields they have no units at, if the turn is **Open** and no showdown or combat is ongoing there.
5. **Recall** (unless an effect says otherwise):
   - unattached non-unit gear at battlefields;
   - non-unit runes at battlefields;
   - unattached permanents and runes in bases other than their controller's.
   - **5a.** Remove facedown (Hidden) cards from battlefields not controlled by the card's controller, to the **owner's trash**.
6. **Stage a Showdown** at each battlefield that had Contested applied and has no ongoing combat. It stays staged while Contested and while the applying player has units there.
7. **Stage a Combat** at each battlefield that had Contested applied, has units of **opposing** players present, and has no ongoing combat.
   - **7a.** If opposing units are no longer both present at a staged (not yet opened) combat, it un-stages.
8. **Remove Contested** from battlefields where the applying player has no units and no showdown or combat is ongoing.
   - **8a.** If that leaves units at an uncontested battlefield their controller doesn't control, **their controller applies Contested**.
9. If **Neutral Open** and one or more Showdowns are staged at battlefields **without** a combat staged, the **Turn Player chooses one**. The showdown begins there.
10. If **Neutral Open** and one or more Combats are staged, the **Turn Player chooses one**. Combat begins there.
    - **10a.** If **Showdown Open** and a combat is staged where a **Non-Combat Showdown** is ongoing, it becomes a **Combat Showdown**.

**Special cleanups (324):**
- *Combat Cleanup* inserts 3c "Heal all units" and 3d "Recall attackers present at the battlefield if defenders are still present" (468.1).
- *Ending Cleanup* inserts 3c heal all units, 3d expire "this turn" effects, and 3e empty rune pools (317.2).
- If a special cleanup triggers another cleanup, it is a **normal** cleanup (324.2).

---

## 5. Resources, costs, and playing cards

### 5.1 Runes, Energy, Power, Rune Pool (160–168, 430–431, 445)

- The Rune Pool is a conceptual per-player bag of Energy (numeric) and Power (per domain, plus universal `[A]`).
- Resources must be **added** to the pool before they can be spent (166.2).
- **Pools empty at the start of each player's Main Phase (all players' pools) and at the end of each turn** (167, 316.3, 317.2.d).
- **Channel (431):**
  - Move runes from the top of the Rune Deck to the board (base), **ready by default**. Effects may say "exhausted".
  - If the deck is short, channel as many as possible.
  - Normal: 2 per Channel Phase.
- **Add (430):**
  - Triggered or activated abilities that Add **finalize immediately when played, even during tasks or resolution, and resolve immediately**. Priority and Focus don't pass. The ongoing task or FEPR step pauses (430.2).
  - Spells that Add use normal spell timing (430.2.b).
  - **Reaction Add abilities can be activated any time costs or payments are required** (430.3, 445.2.c), for example during the pay-costs step or for an applied cost during a move.
- Basic rune abilities:
  - `[E]: Add [1]` gives 1 Energy by exhausting.
  - `Recycle this: Add [C]` gives 1 Power of the rune's domain by recycling the rune (to the bottom of the Rune Deck, owner's order if several, 417.5.a).
  - So **a rune can give both**: exhaust it for energy, then recycle it for power.
- **Pay (445):**
  - Remove resources from the pool. Only amounts ≥1 qualify; `[0]` is "paid" without a pay action and can't be declined (445.1.b).
  - Declining to pay a play cost undoes the play.
  - Declining another cost means the linked effect doesn't happen.
- **XP (728–733):** a per-player numeric resource. Public. Not an object. Not shared with a teammate. Unbounded. Gained and spent by effects (Hunt, Level).

### 5.2 Costs (201–206)

- A cost must be paid to get its linked effect (203).
- A cost is still "paid" if its action is **replaced**, for example a "kill a friendly unit" cost replaced by Zhonya's Hourglass (203.2, 357.2.a).
- If the cost action is impossible, it can't be paid (203.3).
- **Kinds:**
  - **Base cost** (204.1): the printed cost on a card, or the text before ":" on an activated ability (with "or" alternatives, the chosen one is the base cost). For a triggered ability, the "cost within instructions" at the start of its effect.
  - **Additional costs** (204.2): "as an additional cost". Mandatory, or optional with "may".
  - **Costs within instructions** (204.3, 740.4.a): "[do X] to [do Y]". For spells and later parts of triggers, paid on resolution. At the start of a trigger's effect, paid on finalization as its base cost (383.3.b).
  - **Applied costs** (204.4): passive "must pay … to [game action]" (for example Mageseeker Investigator taxing multi-unit moves). Paid as the action is performed, no chain, can't be reacted to. Reaction Add abilities may be used. If not paid, the action can't be performed.
- An instruction to pay with no linked effect is **not a cost** (205). "You may pay X. If you do, Y" checks whether the action was performed; if paying was replaced, Y doesn't happen.
- **Cost references** (206): effects that need "a card's cost" use the **printed (or copied) cost**, never the modified amount actually paid. For abilities, the base cost ignoring alterations unless specified (206.1). Weaponmaster is an exception that includes modifications.

### 5.3 The process of playing a card or token (349–359)

"Played" means the whole process completed (350.1). Steps:

1. **Move to chain** (354): the card or token goes to the chain as a **pending** item; the state closes. If something is resolving, finish that first. If tasks are outstanding, finish those first.
2. **Make relevant choices** (355):
   - "As you play me" choices and actions, including whether to pay **optional additional costs** (Accelerate, Repeat, Show Off decisions).
   - **Unit location**: the controller's base or a battlefield **they control**, by default (355.2.a). Effects can add valid locations (for example Ambush).
   - Modes.
   - Move destinations: a valid move destination is any location other than the current one where the unit may be present (355.4.a).
   - **Targets** (355.6–355.14).
   - **Not** chosen now: targets for triggered abilities of permanents, or for delayed or reflexive triggers generated by this item (355.5.b).
   - Players may not make choices that deterministically lead to illegality later, unless they have no choice (355.16).
   - **Mandatory requirements** must be satisfied where possible. Of conflicting sets, choose one (355.17.a). **Restrictions** must be obeyed or the card fails to finalize (355.17.b).
   - Choices not covered here are made on resolution (355.18).
3. **Determine total cost** (356). Order:
   1. **Base cost modifications**, in any order: "for [Cost]" replaces the base cost; "ignore its cost / Energy cost / Power cost" zeroes the relevant base cost (356.1). Later additions can still raise the total.
   2. **Additional costs**, in any order: mandatory (including **Deflect**) and the optional costs chosen in step 2 (356.2).
   3. **Cost increases** (356.3).
   4. **Discounts** (356.4):
      - **component-specific discounts first**, applied as that component is added, each component floored at 0;
      - then **total-cost discounts**, in any order.
      - A discount's "minimum" applies only to that discount, so ordering matters and the player chooses it (356.4.e example).
      - Discounts can reduce additional costs to 0, and the optional cost still counts as "paid" (356.4.f).
      - Variable discounts are evaluated now and frozen (356.4.g).
   5. **Total cost modifications**: "ignoring any and all costs" sets everything to 0, including non-standard costs (356.5).
   6. Energy and Power can't go below 0 (356.6).
4. **Pay costs** (357):
   - Pay Energy + Power in total. Reaction Add abilities may be activated during this step.
   - Pay non-standard costs (kill, discard, exhaust, recycle…) in any order.
   - Don't pay in a way that deterministically makes later steps illegal (357.3).
5. **Check legality** (358):
   - choices and targets are legal;
   - all costs are paid;
   - the outcome would not create an **illegal state** (for example units of 3 players at one battlefield, or a permanent in another player's base);
   - the timing permission is correct.
   - "Prevented action" effects don't make the card illegal; the instruction is just negated later (358.3.a).
   - **If any check fails, everything done during this process is undone as if it never happened** (358.5). Engine: transactional rollback, including resources spent and costs paid.
6. **Finish finalizing** (359):
   - **Permanents** leave the chain and become board objects: passives become active, rules text executes top to bottom, **units enter exhausted** at the chosen location, **non-unit gear enters ready at base** (359.2).
   - **Spells** stay on the chain as finalized items (359.3). Other pending items are finalized, then opponents get to react, then the spell resolves top to bottom and goes to the owner's trash.

**"Played" for triggers vs checks (420.4–420.5):**
- Triggers on "when you play X" fire **when the card has been completed by its resolution**. A **countered card is not "played"** for those triggers (426.1.b).
- Non-triggered checks ("if you've played a card", Legion, Battering Ram cost) look at **whether the card was finalized**. A countered card still counts (420.4.b).
- References to "playing" that aren't checks refer to the Play action itself, meaning added to the chain (420.5). Example: Astral Heron's "next card you play costs less".
- **Default play sources:** hand and Champion Zone only (420.1.a). Effects may grant others (trash via Flow, facedown via Hidden, and so on). Effect-instructed plays are **Limited** plays and may override costs, locations, and targets (420.3). If nothing is eligible, nothing happens (420.3.c).

### 5.4 Targeting (355.6–355.14, 756–758)

- "Choose" means target. "**Pick**" means not a target (355.7).
- Valid target (355.9):
  - it is in an appropriate zone (board permanent or rune; finalized spell or ability on the chain; player; zone; or an object in an explicitly named zone);
  - it meets all restrictions;
  - it is **not the item itself** (an ability may target its own source).
- **Not targets** (355.10):
  - objects in non-public zones (hand, deck);
  - objects mentioned only as restrictions or permissions ("at a battlefield");
  - objects in costs, trigger conditions, or replacement predicates;
  - programmatic selections ("all units");
  - sets chosen by other players;
  - "must" instructions;
  - "your legend" (versus "a friendly legend", which targets).
  - Public zones are: battlefield zone, bases, trashes, legend zones, champion zones, facedown zones (355.10.a.1).
- **Group targeting restrictions** (355.11), for example "total Might 4 or less": on resolution, if the group no longer satisfies the restriction, the controller chooses a legal subset with the **maximum** number of legal targets.
- "Up to N" and "any number" may choose 0 targets (355.13).
- **Split damage** (355.14):
  - each chosen unit is a target;
  - at most as many targets as damage (including bonus damage, 715.3);
  - the split is decided on resolution, each target gets ≥1;
  - if targets exceed available damage on resolution, the controller drops targets, but never below the damage amount.
- **Untargetability** (756–758): "can't be chosen by [category]" makes it an illegal target. If it becomes untargetable after targeting, it mistargets. If the category membership changes back, it is legal again.

### 5.5 Resolution, illegal targets, fizzling (359.3.e)

- **Spells resolve even if some or all targets are illegal** (359.3.e.1). There is no full "fizzle"; the spell still counts as played and its non-target instructions run.
- A target is illegal on resolution if it no longer meets the requirements, including restrictions imposed by other effects such as a facedown-play restriction. It is also illegal if it **changed zones to or from a non-board zone**, even if it came back (it is a new object) (359.3.e.2, e.4).
- If it left and re-met the requirements while still the same object, it is legal (e.3).
- **Ignored vs Negated** (359.3.e.6):
  - Instructions that can't be followed because of illegal targets or unavailable info are **Ignored**.
  - Instructions that fail for other reasons (prevented, replaced, impossible) are **Negated**.
- Multi-target instructions run on the remaining legal targets. If **all** targets are invalid, the instruction doesn't execute (e.7, e.8). This process is called **Mistargeting** (e.9).
  - Counting "how many targets" includes mistargeted ones still in the relevant zone, but not ones that changed non-board zones (e.9.a).
- Partial instructions are followed as far as possible (e.11).
- **Null info:** checking info about an illegal target or an object that left returns null, and dependent instructions are ignored (e.12). Costs and effects that moved something can "look back" (e.13).
- **Linked instructions** (e.14):
  - If the earlier linked instruction was **Ignored**, the later one is ignored.
  - If it was **Negated**, the later one still runs, unless the later one references the action itself ("if you do") (e.14.b). That reference is only to the action happening and to whom, not to its details (e.14.c).
- A spell that leaves the chain mid-resolution stops executing (e.15).
- Delayed abilities whose window already ended are not created (e.16).
- **Referents** ("here", "my", "its") are checked when the instruction executes (359.3.f.2).
  - Trigger-condition info is captured when the condition is met (f.3). Example: Lillia's "there".
  - "Enemy" and "friendly" in a triggered ability are relative to the **ability's controller** at execution (f.4).

### 5.6 Counter (426)

- The countered card or ability does nothing and is removed from the chain. Cards go to the trash.
- It is **not "played"** for play triggers.
- **No refunds**, including additional costs.
- Distinct from "removed from chain" when a trigger lacks targets or isn't paid (403.4.a, 405.2.a): that is "never finalized", not countered.

## 6. Movement, battlefields, control, showdowns, combat, scoring

### 6.1 Standard Move (144, 421.3)

- An inherent **discretionary** action of every unit.
- Timing: only during the controller's **Main Phase**, never in a Closed State, never during a showdown or combat (144.1). In practice, **Neutral Open on your turn**.
- **Cost:** exhaust the unit(s) (144.2). An exhausted unit can't standard-move.
- Several units may move as **one action**. They must share the **same destination**; origins may differ. All exhaust simultaneously (144.3).
- Allowed routes:
  - base → battlefield;
  - battlefield → own base;
  - battlefield → battlefield **only with Ganking** (810).
  - No base → base.
  - Special battlefields may add routes (Baron Pit token: "Units can move here from anywhere").
- Can't move to a battlefield that has units from **2 other players**, or where a combat between 2 other players is ongoing or staged (144.4.a.1, 449.2.a, 451.2).
- In team modes, you can't move into a battlefield **occupied by a teammate** (449.2.b), and you can't standard-move a teammate's units (491.8.c.2).

### 6.2 Movement in general (447–455)

- Moving is a **Limited** action, except the standard move, which is discretionary (448, 421).
- A Move is a permanent going from one board space to another. **Corrective recalls** and attached cards travelling with their top-most card are **not** moves (448.1). Changing zones is not a move (448.2).
- Moves are **instantaneous**. They don't use the chain and **can't be reacted to** (448.3).
- If an effect would move a unit somewhere it can't be (for example into a multiplayer combat between two others), the unit is **recalled** instead (449.2.c).
- The destination becomes **Contested** if it is an uncontested battlefield not controlled by the mover's controller (452).
- After a move completes, **perform a cleanup** (455). This is where showdowns and combats get staged.
- **Recall** (456–460):
  - Relocation to the owner's base that is **not a move**. It doesn't fire move triggers and **can't be prevented** by move restrictions.
  - It keeps damage and statuses unless the source says otherwise.
  - Non-unit gear (without Deploy) at a battlefield is recalled in the next cleanup (459.1).

### 6.3 Showdowns (316.8, 341–348)

- A **Showdown** is a structured window where players alternate **Focus** in a Showdown Open state, playing Action and Reaction cards and abilities.
- **Non-Combat Showdown:** units move to (or are played to) a battlefield with no enemy units, and Contested is applied. In the next cleanup, a Showdown is **staged** (323.7). If the state is Neutral Open, the **Turn Player picks** which staged showdown begins (323.11).
- When it begins, the player who applied Contested gets **Focus** (345).
- Each spell played during a showdown creates a chain as normal (342.1). When that chain is empty again, Focus passes to the next player in turn order, unless the chain was trigger- or Add-initiated (346).
- If units of another player arrive during a non-combat showdown, it becomes a **Combat Showdown** in the following cleanup (316.8.b.1.a, 323.13).
- **End:** all players pass Focus once in sequence (347.2.a, 348).
  - **Combat Showdown** → continue with the combat steps (348.1).
  - **Non-Combat Showdown** → if only one player's units remain and that player doesn't control the battlefield, they **establish control**. That is a **Conquer** if they haven't scored it this turn (348.2.a).

### 6.4 Combat (316.7, 461–468)

- **Staged** when units of **two opposing players** are at a battlefield (with Contested applied) and the steps haven't started (463).
- **Combat begins** when:
  - a cleanup occurs,
  - the chain is empty,
  - a combat is staged,
  - and no showdown or combat is ongoing elsewhere (462).
- If several are staged, the **Turn Player chooses** (463.1, 323.12).
- If a staged combat stops being staged (one side left), it doesn't happen (463.2).
- If a showdown is already ongoing at that battlefield, it becomes a Combat Showdown (462.1).
- **Exactly two players** per combat (316.7.d, 464). In multiplayer, third parties can't move into or play units at a staged or ongoing combat battlefield. Forced plays go to base instead, and "here" is reassigned to base (464.2).

**Step 1 — Combat Showdown Step (466):** tasks in order:
1. Start-of-combat effects. If it opened with a new combat showdown, start-of-showdown effects happen simultaneously.
2. Establish **Attacker** (the player whose units applied Contested; they get Focus if the showdown is new, otherwise the Focus holder keeps it) and **Defender** (the other player). Players and their units at the battlefield get the designations. Units arriving later get them in subsequent cleanups (323.2).
3. Attack and defend triggers go on the chain: the **attacking player first**, then non-defender players in turn order, then the **defending player** (466.2.d.1).
   - Attack and defend triggers fire the **first time** a unit or player gains the designation in that combat (383.4.e–f).
   - If triggers were added, the state closes ("Combat Chain"). The Combat Chain does **not** pass Focus when it empties (346.1). Otherwise the showdown proceeds Open.
4. Normal showdown play follows until all pass Focus.

**Step 2 — Combat Damage Step (467):** only if both attacking and defending units remain.
- Sum Might of all attackers and of all defenders, using current Might.
  - Negative Might counts as 0 (143.2.c).
  - **Stunned units contribute 0** (424.1.b).
- **Starting with the Attacker**, each player assigns damage equal to their sum among the **opponent's** units. **Assigning is not dealing.** All assigned damage is then **dealt simultaneously** (467.2.c.1).
- Assignment rules:
  - **Lethal in full before moving on:** a unit must be assigned lethal damage before any damage goes to another unit (467.2.c.3).
  - **No overkill:** no unit may get more than the minimum lethal amount unless no other units remain to assign to (467.2.c.4).
    - Lethal accounts for existing damage.
    - Lethal accounts for prevention and doubling applied to the assignment itself (467.2.c.4.a, c.5). Example: a 2-Might unit with "prevent 3" needs 5 assigned.
    - Replacement effects are applied at assignment, so they aren't applied again on dealing. If several apply, their order is chosen by the damaged unit's controller.
  - **Requirements:** Tank (first), Backline (last). Equal-priority units are in any order (c.6, c.7). If one unit has conflicting requirements (Tank and Backline), the assigner chooses which to honor (c.8, c.9).
  - A unit that **can't be dealt damage** has no lethal amount and is **exempt** from the mandatory ordering (c.10). A mere prevention shield does not exempt.
- Then: **skip the FEPR process and cancel any outstanding tasks; proceed to the Resolution Step** (467.3). See ambiguities.

**Step 3 — Resolution Step (468):**
1. **Combat Cleanup:** a normal cleanup plus:
   - **3c** heal all units (all units in the game, not just in the combat);
   - **3d** **recall attackers** at the battlefield **if defenders are still present**.
   - Step 3a (lethal kills) happens before 3c, so damaged units die first, then survivors heal.
2. Resolve any chain items from combat damage and the cleanup.
3. **Determine the combat result** (468.3):
   - A player **won** if they had a designation and are the only player with units remaining.
   - A player **lost** if they are the only player without units remaining.
   - Units inherit their controller's result.
   - **"No Result"** if units were recalled in 3d, if both have units, or if neither has units. If No Result and both still have units, **stage a Showdown and a Combat again** at this battlefield.
4. Resolve result triggers.
5. If no showdown or combat is staged here, the player with units remaining **establishes control** if they didn't already have it. **Clear Contested.** If no units remain, the battlefield becomes **uncontrolled**. **Remove hidden cards** whose controller ≠ the battlefield's controller. Establishing control is a **Conquer** if not yet scored this turn. It can be the defender (468.5.e).
6. Resolve control triggers.
7. **Combat ends:** remove designations, then end-of-combat effects, then "this combat" effects expire (468.7).

Combat terms (740):
- "**in combat**": at a battlefield with an ongoing combat **and** holding a designation.
- "**alone**": no other friendly units at the same location.
- "**one on one**": both it and the enemy unit there are alone.
- A "**tie**": units of different players at the combat battlefield during step 3d of the combat cleanup.

### 6.5 Control establishment summary

| Situation | Result |
|---|---|
| Units of only one player at a battlefield after a showdown or combat ends, and they didn't control it | Establish control → **Conquer** (if not scored this turn) |
| Battlefield controlled, controller has units there, no fight | Control maintained (190.4.a) |
| Controller has no units there, Open state, no fight | Lose control in the next cleanup (323.5) |
| Combat with both sides alive after damage | Attackers recalled (combat cleanup 3d); defender keeps control or establishes it |
| Combat where everyone died | Battlefield becomes uncontrolled (468.5.b) |
| Battlefield lost control | Facedown card there is trashed in cleanup (107.3.d, 323.6.a) |

### 6.6 Scoring, Conquer, Hold, Final Point (469–474, 194)

- **Scoring** (470) is seizing or keeping control of a battlefield **you haven't scored this turn**. It is distinct from "gaining points".
  - Card text "Score X points" means *gain points*, not the scoring process (470.2).
  - "Score" without a number refers to the scoring process (470.3).
- Two ways to score (471):
  - **Conquer:** you gain control of a battlefield you haven't scored this turn.
  - **Hold:** you keep control of a battlefield during your **Beginning Phase (Scoring Step)**.
- **Once per battlefield per player per turn**, by either method (472). In 2v2, **once per team** (491.8.b).
- When a player scores (473):
  1. **Gain up to 1 point**, subject to the **Final Point rule** (473.1.b): if the point comes from a **Conquer** and the player's total is **≥ Victory Score − 1**:
     - if they have **scored every battlefield this turn** (including this one), they gain the final point;
     - **otherwise they draw a card instead**.
     - Points from **Hold**, card effects, and Burn Out are **not** subject to this restriction (473.1.a.1).
     - 2v2 variant: battlefields occupied by an ally during that turn's Beginning-Phase scoring step are excepted from "every battlefield" (491.8.g).
  2. **Score triggers** at that battlefield: Conquer abilities if conquered, Hold abilities if held. They can only trigger once per turn per player per battlefield (473.2).
- Conquer and Hold effects (383.4.c–d) belong to units present at the battlefield, or to things referencing the player who scored. **They trigger even if the point gain is negated or replaced** (383.4.c.2.c, d.2.c).
- "Activate the conquer effects" (383.4.g) checks the conditions as if that part were fulfilled, but no actual conquer event occurs. Example: Red Brambleback's extra trigger doesn't apply.
- **Winning** (194, 323.1, 474):
  - Checked in each cleanup: ≥ Victory Score **and** strictly more than every opponent.
  - Other ways to win: an effect says so, or you are the only player remaining (195).
  - An effect saying a player loses removes them immediately (195.1).
  - The Burn Out chain win is immediate (432.3.c.1).
- **Burn Out point to opponent** (194.1.d) is chosen by the burning-out player.

---

## 7. Abilities, triggers, replacement effects, timing details

### 7.1 Ability types (360–362)

The types are Passive, Replacement, Activated, Triggered, Delayed, Reflexive (a trigger subtype), and Linked.

### 7.2 Passive abilities (363–366)

- Statements of fact, possibly conditional ("if" or "while").
- On permanents, active only on the board.
- Off the board, they self-describe their zone. Example: "Play me only during an opponent's turn" works from any zone the card can be played from.
- Cost-altering passives apply in any zone the card can be played from (366.2).
- "Once each turn" passives become inactive after N applications (386.3).

### 7.3 Replacement effects (367–375)

- Identified by "as", "would", "instead". They alter an event **before it happens** (370.1.c).
- Some game actions are themselves replacements: **Burn Out, Prevent, Skip, Double damage** (369.2, 432.5, 438.7, 444.4, 433.1.b).
- "As X happens, do Y" replaces X with X + Y (370.1.b.1).
- Unit-entry replacements: "I enter ready"; Baron Nashor "I enter there" (369.3).
- **Each replacement applies at most once** to an event and to its replacement chain (370.2). This prevents loops. Example: two Zhonya's Hourglasses.
- Secret-zone timing exception: see §2.3 (370.1.c.1).
- An object entering its active zone before the event can replace it (370.3).
- An object leaving its zone **simultaneously** with the event can still replace it (370.4). Example: Soraka saving units that die with her.
- **"Once each turn" / "may"** (371): an unapplied optional replacement doesn't use up its once-per-turn charge.
- **Ordering** (372–373):
  - The **controller of the affected object** (or the affected player) orders multiple replacements on the same event. For an uncontrolled battlefield, the Turn Player orders them.
  - Simultaneous events are each considered separately. A controller orders their own replacements across events.
  - Executions with different controllers go in **turn order**.
  - **Game actions in replacements happen before simultaneous unmodified events** (373.1.a). Example: a saved unit is healed and recalled before the other unit dies.
  - Each replacement is applied in **one uninterrupted sequence** across a set of simultaneous events (373.2).
- Controller of a replacement = controller of its source (374).
- Replacements **inherit modifications** of the original event. Example: an extra token copy also enters exhausted (375).

### 7.4 Activated abilities (376–381, 399–407)

- Form `Cost: Effect`. Card text says "use" or "play".
  - "When you use or play an ability" triggers fire **on resolution** (377.2.a).
  - "Use only while…" conditions must be true to activate (377.2.b).
- Uses the chain (non-card item → closed state). Same steps as playing a card:
  1. activate or trigger;
  2. choices ("you may" decision for triggers; targets);
  3. total cost;
  4. pay;
  5. legality;
  6. becomes finalized.
- Activated abilities with no legal choices can't be activated (403.3).
- Who decides:
  - the source's controller;
  - if the source is uncontrolled and not a battlefield, its owner;
  - or the player the ability names (378).
- Default timing:
  - only on that player's turn, **Main Phase, Open State** (381);
  - not during showdowns for unit and gear abilities (145.2, 151.2);
  - **Action** extends to showdowns;
  - **Reaction** extends to closed states and any turn.
- **Add abilities** resolve immediately (401.2, 430).

### 7.5 Triggered abilities (382–389)

- Recognized by "When…", "At [time]…", "The [Nth] time…".
  - If an Nth-time condition is met multiple times simultaneously, the controller picks one instance; it triggers once (383.1.b).
- **Trigger condition includes an "if" immediately after it** (intervening-if style): checked when the condition is met. If false, the trigger is not put on the chain (383.2.a.1). An "if" later in the text is checked on resolution.
- Conditions are evaluated **after** the inciting event is processed, except **leaves-the-board** triggers (383.2.c).
  - Objects entering the trigger's active zone simultaneously with the event do trigger (Immortal Phoenix).
  - Objects leaving their active zone simultaneously do **not** (Viktor dying alongside another unit) (383.2.c.1–2).
  - **Leaves-board and own-death triggers (Deathknell)** are processed **immediately before** the zone change, after replacement effects. If the death is replaced, no trigger (383.2.c.3).
    - Engine: snapshot location, attributes, and so on at that moment (383.2.c.3.b, 808.1.d.3).
    - Note 808.1.d.1 says the trigger is **removed from the chain** if the permanent isn't actually sent to the trash.
- **Putting on the chain** (383.3): it behaves like an activated ability.
  - If the effect begins with "**you may / they may**", the controller decides **during finalization**; declining removes it as if it never triggered. A later "may" is decided on resolution.
  - A cost within instructions at the start (or right after the opening "may") is the trigger's base cost and must be paid to finalize. The player may decline to pay; then it is removed, not countered (383.3.b, 405.2).
  - If no legal targets exist, it is removed (not countered). If legal options exist, they **must** be chosen (403.4).
  - Triggers can go on the chain in **any state, on any turn** (383.3.c).
  - **Simultaneous triggers:** each controller orders their own. Across players, **Turn Player first, then turn order** (383.3.d.1). In combat: **attacker first, then others, then defender** (466.2.d.1).
  - "Once each turn" / "N times each turn" triggers don't trigger after N performances. A declined optional trigger doesn't count (383.3.e, 386).
- **Named trigger categories** (383.4): Play Effects ("When you play me/this"; put on the chain after the permanent enters), Targeting Effects ("When you choose me"; fire when targeted), Conquer Effects, Hold Effects, Attack Triggers, Defend Triggers. Also "activate the X effects of…" (383.4.g).
- Triggered abilities of permanents only evaluate on the board (384). Cards elsewhere self-describe (385).
- **Reflexive triggers** (387–389): "Do this:" / "Do one of the following:" / "Do this N times:".
  - They create new chain items (pending) when their condition is met, during resolution.
  - If several are created, they are added in order, only up to step 1 (389.2).
  - A leading "you may" is decided on finalization.
  - Abilities created by a spell this way share kill attribution with the spell (429.5.d).
- **Delayed abilities** (390–393):
  - Delayed triggers: "at end of turn", "the next time…".
  - Delayed replacements: "the next time X would…", "then recycle/banish it". The "then banish it" form means: if it would leave the chain after being finalized and not by its own execution, banish it instead (391.3.a).
  - Delayed passives: "the next spell you play this turn deals 1 bonus damage".
  - Delayed linked abilities: last as long as the affected object stays in the appropriate zone.
  - They operate regardless of whether their source still exists (393).
  - Info for delayed triggers is captured when the delayed ability is created (359.3.f.3.a).
- **Linked abilities** (394–398): abilities on the same object, or granted by the same source, that reference each other. They interact only with objects affected by their linked partners. Example: The Zero Drive plays only units *it* banished (398, 428.3.a).

### 7.6 Responsibility and attribution (412, 429.5)

- Each game action is the **responsibility** of at most one player: the one who performs it (412.1). Game-procedure actions are no one's responsibility.
  - "When you [do X]" triggers on actions you are responsible for (412.4).
  - Deal: the controller of the damage source is responsible (418.6.b.4).
- **Attribution** belongs to spells and abilities, for Kill (412.5).
  - Lethal-damage cleanup kills are attributed to the spell or ability that resolved immediately before and dealt the damage (429.5.c).
  - Combat kills are attributed to the combat damage sources (429.5.c.2).
  - Abilities created by an object attribute to both the ability and the object (429.5.d).
- "Did X **with** [object]" requires attribution, control, and responsibility together (412.6).

### 7.7 Simultaneity and ordering summary (engine rules)

1. Game actions are never truly simultaneous. Simultaneous triggers and effects are sequenced Turn Player first, then turn order (303.2.a).
2. **Events** can be simultaneous only if produced by the same single game action or change in state (370.1.a.2). "Kill up to two units" is simultaneous; "kill A, then kill B" is not.
3. Replacement execution precedes simultaneous unmodified events (373.1.a).
4. Recycling ≥2 cards to the Main Deck goes in **random order**; to the Rune Deck, in the **owner's chosen order** (417.5).
5. Detaching on the top-most card's zone change happens in the order chosen by the top-most card's controller (719.5.a).

---

## 8. Keywords (800–832) — complete list

The PDF defines **28** keywords, in this order: Accelerate, Action, Assault, Deathknell, Deflect, Ganking, Hidden, Legion, Reaction, Shield, Tank, Temporary, Vision, Equip, Quick-Draw, Repeat, Weaponmaster, Ambush, Hunt, Level, Unique, Backline, Empower, Empowered, Flow, Deploy, Disarm, Show Off.

Also relevant but **not keywords**: Mighty (706), Buff (701), Stun (424), XP (728), Predict, Burn, Add.

General keyword rules (801–803):
- Keywords can be granted or removed. Without a stated duration, the grant or removal lasts while the object stays on the board or in its current non-board zone.
- How duplicates behave depends on each keyword.
- Keywords execute in top-to-bottom card order.

Keyword classes:
- **Permissive:** Action, Reaction (and Quick-Draw partly).
- **Passive:** Assault, Deflect, Ganking, Shield, Tank, Backline, Ambush, Flow, Deploy (partly), Show Off.
- **Triggered:** Deathknell, Temporary, Vision, Weaponmaster, Hunt, Disarm, Quick-Draw, Deploy (partly).
- **Activated:** Equip, Empower.
- **Dependent:** Legion, Level, Empowered.
- **Optional additional cost:** Accelerate, Repeat.
- **Deck constraint:** Unique.
- **Hide prerequisite:** Hidden.

| # | Keyword | Kind | Functional text (paraphrase; quotes where precision matters) | Stacking | Implementation notes |
|---|---|---|---|---|---|
| 805 | **Accelerate** | Optional additional cost (units) | "As you play me, you may pay [1][C] as an additional cost. If you do, I enter ready." The power must match one of the unit's domains; a domainless unit pays [A]. | Redundant | Paying creates a **delayed replacement** (enter ready instead of exhausted). It still applies if the keyword is lost mid-finalization. It is **not** a "ready" event, so ready-triggers don't fire. No function on the board. With "ignore cost", the Accelerate cost is still added (356.1.b.3 example). |
| 806 | **Action** | Permissive | Card: "can be played during showdowns on any player's turn". Ability: "can be activated during showdowns on any player's turn". Formatted `[Action]` / `[Action][>]`. | — | Only extends timing. A unit with Action still has normal location rules. Conditionally granted Action may be satisfied while on the chain; if not satisfied at check legality, undo (806.4). |
| 807 | **Assault X** | Passive (units) | "While I am an attacker, I have +X [M]." X defaults to 1. | **Summed** | Active while the Attacker designation is held. Arithmetic layer. |
| 808 | **Deathknell** | Triggered (permanents) | "When I die, [Effect]." Past tense in the effect refers to when the trigger was added. | Each instance triggers separately; the controller orders them | The trigger is pending **before** the card moves to the trash. Snapshot info. If the death is replaced (not sent to the trash), the trigger is removed. Fires for both lethal-damage cleanups and kill instructions. |
| 809 | **Deflect X** | Passive | "Spells and abilities an opponent controls that target [me] cost [X] Power **of any domain** more … for each time they choose [me]." X defaults to 1. | **Summed** | **Mandatory additional cost** (356.2.a.2). Counts per choice (Repeat or multi-target choosing it twice pays twice). Effects may say "ignore Deflect". |
| 810 | **Ganking** | Passive (units) | "I may move to a battlefield from another battlefield with a standard move." | Redundant | Adds a route only; no extra moves or costs. |
| 811 | **Hidden** | Hide prerequisite (spells, units, gear) | "While this card is in your hand or in your Champion Zone on your turn during an Open State, you may pay [A] to hide this facedown at a battlefield you control that doesn't already have a facedown card hidden there for as long as you control that battlefield. Beginning on the next turn, this gains [Reaction] and you may play this, ignoring its base cost." | Redundant | See §8.1. |
| 812 | **Legion** | Dependent | "If you have played another card this turn, this card gains [Text]." A card other than this one must have been **finalized** by you this turn. | All Legion instances on your cards are satisfied by one card | A countered card still counts (420.4.b). The "another card" must be a Main Deck card (Silver Rule 052). Tokens aren't cards. Runes, legends, and battlefields aren't cards for effects. See ambiguities. |
| 813 | **Reaction** | Permissive | All of Action, plus "can be played/activated during Closed States on any player's turn". | — | Conditional grant handled as for Action (813.4). Units with Reaction keep their location rules. A Reaction spell played onto a chain resolves before the items under it. |
| 814 | **Shield X** | Passive (units) | "While I am a defender, I have +X [M]." | **Summed** | Active while the Defender designation is held. |
| 815 | **Tank** | Passive (units) | "I must be assigned lethal damage before any other unit with the same controller as me that does not have [Tank]." | Redundant | Damage assignment ordering. Several Tanks may be ordered freely among themselves. |
| 816 | **Temporary** | Triggered (permanents) | "At the start of this permanent's controller's Beginning Phase, before scoring, kill this." | Triggers once regardless of count | It is a trigger, so it uses the chain (respondable). Inactive while attached (for example an attached gear with Temporary doesn't trigger, 722.2 example). |
| 817 | **Vision** | Triggered (permanents) | "When this is played, [Predict]." Trigger: the permanent entering the board. | Each instance triggers separately | Each instance makes its own recycle decision. Without a recycle, each sees the same card. |
| 818 | **Equip [Cost]** | Activated (Equipment gear) | "[Cost]: Attach this gear to a unit you control." The chosen unit is a **target** and becomes the top-most card. | Multiple instances = multiple abilities | Triggers caused by paying or choosing go above it, pending. The unit becomes **Equipped** (an event and a state). Default activated-ability timing applies (Main Phase, open, not in showdown) unless the text alters it. Can be referenced while rules text is inactive. |
| 819 | **Quick-Draw** | Triggered + permissive (Equipment with Equip) | "[Reaction]" and "When you play this, attach it to a unit you control." | No effect beyond the first | Lets equipment be played at Reaction speed and auto-attach. |
| 820 | **Repeat [Cost]** | Optional additional cost (spells and abilities) | "You may pay [Cost] as an additional cost as you play this. If you do, execute the instructions of this chain item one additional time during resolution." | Each instance is paid separately, once each | **All choices for the repeat execution are made in Make Relevant Choices** and may differ (ordered targets). Only "played" once. "As you play" instructions do not repeat (135.2.b.3 example). |
| 821 | **Weaponmaster** | Triggered (units, play effect) | "When you play me, you may choose a Card you control with the Equipment tag… Pay the cost of its Equip ability, reduced by [A], to attach it to this unit." | Each instance triggers separately | Ignores Equip timing. Doesn't actually activate Equip, so "when you play an ability" discounts don't apply, but static Equip-cost modifiers do. Not reduced if the cost has no [A]. Can't be paid if there is no Equip cost. On failure, the equipment stays where it is. The unit isn't "chosen" (no targeting triggers). Makes "necessary portions" of the equipment's inactive rules text active (725.3). |
| 822 | **Ambush** | Passive (units) | "I may be played to a battlefield where you control Units" and "I have [Reaction] as long as I'm being played to a battlefield where you control Units." | Redundant | Adds a valid play location. If no units remain there before finalization completes, Ambush's permission fails (other permissions may still apply). "Ambush" as a verb means play with Ambush permissions (Rengar extension). |
| 823 | **Hunt X** | Triggered (units) — Conquer **and** Hold effect | "When I Conquer or Hold, my controller gains X XP." | **Summed** | Fires only for units present at the scoring. |
| 824 | **Level N** | Dependent | "While you have [N] or more XP, this card gains '[Text]'." | — | Re-evaluated continuously. Follows the current controller's XP. |
| 825 | **Unique** | Deck constraint | Max 1 copy per name in the deck. | — | No gameplay effect. A Unique Signature card still counts in the 3-signature cap. |
| 826 | **Backline** | Passive (units) | "I must be assigned lethal damage after any other unit with the same controller as me that does not have [Backline]." | Redundant | Effects may say "ignore Backline while assigning combat damage here" (766). Conflict with Tank: the assigner chooses which one to honor. |
| 827 | **Empower [Cost]** | Activated (permanents, legends) | "[Cost]: Empower this. Play only if not Empowered." The source isn't a target. | Multiple = multiple abilities | Creates the **Empowered** status (an event). Some objects may be empowered multiple times (stacking status, 442.1.c.1). Disempower removes one (443). |
| 828 | **Empowered** | Dependent | "While I have the Empowered status, this card gains '[Text]'." | — | A "When I become Empowered" dependent trigger fires at the moment of empowering (828.1.d, 725.4). |
| 829 | **Flow [Cost]** | Passive (spells) | "You may play this from your trash for its flow cost. Then banish it." | Choose one Flow cost if several | Alternate cost replacing the base cost. Normal timing. The banish is a delayed replacement: if it would leave the chain after finalization (not by its own execution), banish it instead. |
| 830 | **Deploy** | Passive + triggered (gear) | "This may be played or created to any battlefield", "Play or create this only to a battlefield", "If this is not a unit, it is not recalled in cleanups", "When an opponent holds here, kill this." | Redundant | Includes enemy-occupied and open battlefields. Can be moved. Exempt from cleanup step 5 recall and from the 459.1 recall. |
| 831 | **Disarm X** | Triggered (units), attack trigger | "When I attack, give an enemy unit here -X [M] this turn." | **Summed**; triggers once with the total | Uses the attack-trigger rules (once per combat). |
| 832 | **Show Off [Object]** | Passive (cards) | "As you play [me/this], you may reveal [Object] from your hand and/or pick [Object] from among friendly game objects on the board." | Instances are separate; linked to their granting source | Decided during finalization (Make Relevant Choices). Information about shown-off objects is **snapshotted** at show-off time. Shown-off objects leaving later (even as a cost) doesn't prevent finalization. Revealing from hand is a real reveal of private info. |

### 8.1 Hidden / Hide / facedown play in detail (422, 811, 107.3)

**Hide is a discretionary action** (422.2). It is not Play and opens no chain (811.1.c).

Requirements:
- The card is in hand or the Champion Zone;
- it is your turn, in an Open State;
- you pay `[A]`;
- the target battlefield is one **you control**;
- its facedown zone is not full (default capacity 1).

After hiding:
- The card is **private** to its controller.
- **Starting the next turn** (any player's turn), it gains **Reaction**, and it can be **played from facedown ignoring its base cost** (additional costs and increases still apply).
- The Reaction property is **not public knowledge** (811.6.a).
- A facedown card is **not** "a card with Hidden" for references (811.5.a).

Playing from facedown:
- It opens a chain (811.1.c.3).
- A **hidden permanent must be played to that battlefield**, including gear (overriding the base-only rule).
- **Hidden spell targets** must be chosen among options **at that battlefield**, unless the targeting restriction makes that impossible. Each target is evaluated individually.
- **Play-effect targets** of a hidden permanent must be at the battlefield it was **played to**.
- A hidden spell with **no valid targets** under these restrictions can't be played from facedown.
- If a hidden spell or play effect plays a unit, that unit must be played at that battlefield.
- New choices keep the restriction (753.3).

Alternatively, a Hidden card can just be played normally for its cost (811.3).

Losing control of the battlefield → the facedown card is trashed in the next cleanup (323.6.a) or in combat resolution (468.5.c). If a facedown card changes zones or the game ends, it is revealed to all (422.4).

Engine: model the facedown zone per battlefield with `capacity: u8`, a card with `controller`, `owner`, and `hidden_on_turn: TurnId`. The "gains Reaction" check is `current_turn > hidden_on_turn`.

### 8.2 Related non-keyword mechanics

- **Mighty** (706–711):
  - A unit *is* Mighty while its Might is ≥5.
  - It *becomes* Mighty on the transition from <5 to ≥5. That is an **event** (it can be replaced or skipped).
  - Board units use current Might. Units in non-board zones use **printed** Might.
- **Buff** (427, 701–705):
  - A +1 Might counter. **Max 1 per unit** unless permitted.
  - Buffing an already-buffed unit does nothing and fires no "when buffed" triggers.
  - Spend = remove one buff from a unit **you control**.
  - Buffs are counters and are **not targeted**. They are removed when the unit leaves play.
- **Stun** (424):
  - Binary. Can't re-stun (so "when you stun" doesn't fire on an already-stunned unit).
  - A stunned unit contributes no Might to combat damage, but still needs full lethal damage.
  - Ends in end-of-turn cleanup step 3d.
- **Bonus Damage** (712–715):
  - A property of a Deal action. All instances are summed; never negative.
  - It applies per target for multi-target deals, and to the pool for split damage (which can raise the target cap).
  - No Deal action → no bonus.
  - Prevention and replacement include the bonus in their totals.
- **Counters** (741–749):
  - Objects without a controller. Not targeted; chosen on execution.
  - Spend requires controlling the host.
  - Lost on moving to a non-board zone.
  - Moving between hosts is instantaneous.

---

## 9. Layers, continuous effects, numeric rules, choices

### 9.1 Layers (475–482)

Layers are evaluated **continuously** for all objects at once, each object separately (478.1).

**Object-level dependency:** if an effect's applicability depends on another object's characteristics, evaluate that object first. Follow dependency chains to the end. For loops, evaluate the minimal loop set **simultaneously, layer by layer** (478.1.a–c).

The process **repeats until stable**. Each effect applies only once across all passes, and removals also apply once (478.2–478.4). This handles cases like Fiora: a buff raises Might to 5, then the ability layer grants keywords.

**Layer order (479):**

1. **Copy effects.** Replace or add copyable traits: name, supertype, type, tags, cost, domain, rules text, effect text, might, might bonus, flavor, art. A token's copyable traits are those it had at creation. "Created as a copy" is **not** a copy effect; it has the copied traits as printed (446.3).
2. **Trait-altering.** Name, supertype, type, tags, **controller**, cost, domain, **base Might**, base Might Bonus. Phrases: "become(s)", "give", "is", "are".
3. **Ability-altering.** Keywords, passives, appending or removing rules text, effect text. Effect text of attached cards is appended here.
4. **Arithmetic.** Might, Energy cost, Power cost.
   - **Increases first, then decreases** (479.4.e).
   - Might Bonuses of attached cards apply here.
   - **Snapshotting:** limits ("to a minimum of 1", "increase to 5") on **non-passive** sources are computed once when applied and remembered. **Passive** sources re-evaluate (479.4.b).
   - "Increase by a negative amount" becomes 0 (479.4.c).

Within a layer:
- **Dependency** first (480–481): A depends on B if applying B changes A's existence, A's set of affected objects, or A's outcome. Apply B, then A immediately. If they are mutually dependent, there is no dependency.
- Otherwise **timestamp** order (482): relative order of when each effect started applying.
- Rules text that becomes inactive loses its timestamp, and gets a new one when reactivated (482.2).

**Double** (433):
- Adds an effect of +current value, for the stated duration.
- Example: a 5-Might unit (with Shield) doubled gets +5. After Shield stops applying, it is 8.
- Doubling damage is a replacement effect ("take double that damage instead"). The source is unchanged.

**Swap** (434): creates an increase on the lower value and a decrease on the higher value by the difference. Equal values do nothing.

### 9.2 Inactive text and dependent keywords (720–727)

- Inactive text doesn't trigger, apply, or activate. It is still present for **references and targeting eligibility** (Spinning Axe example) (722).
- Effect text is inactive unless attached. Rules text is never inactive by default.
- Exceptions (725): text that applies or triggers *during* attaching or detaching; Weaponmaster's reference to Equip; dependent triggers whose condition occurs at the same moment the dependent condition becomes true.
- Dependent keywords (727):
  - The dependent ability is inactive until its condition holds.
  - Multiple dependent keywords on one ability must **all** hold.
  - Triggers must be active to evaluate, but if one becomes active at the same moment as its trigger condition, it triggers.
  - Pending chain items are unaffected by later deactivation.

### 9.3 Attachment (435–436, 716–719)

- Only non-unit objects can be attached. An attached object that becomes a unit detaches.
- **One top-most card per attached card.** Attaching to a new card detaches it from the old one. Attaching to the current one does nothing.
- An attached card:
  - has its rules text inactive and its effect text appended to the top-most card;
  - adds its Might Bonus to the top-most card;
  - keeps its types and tags;
  - remains targetable;
  - **can have a different controller**, and control changes don't propagate;
  - keeps its own status independently (exhausted, stunned, and so on), except location (719.4).
- The location follows the top-most card. Attaching is **not a move** (435.4.a).
- On detach, the card stays at the top-most card's location. If it is non-unit gear at a battlefield, it is recalled next cleanup.
- When the top-most card leaves the board to a non-board zone, all attached cards detach at its **last** location, in the order its controller chooses (436.4.b, 719.5).

### 9.4 Numeric and rounding rules

- No fractional arithmetic appears anywhere in the rules, so **no rounding rules** exist. All values are integers.
- Floors:
  - Energy and Power costs ≥ 0 (356.6);
  - component discounts ≥ 0 (356.4.c.2);
  - points ≥ 0 (194.4);
  - "prevented" damage dealt ≥ 0 (438.2.a);
  - Bonus Damage ≥ 0 (714.2).
- Might **can be negative** internally but is treated as 0 when referenced and in combat sums (143.2.c).
- Valid damage is an integer ≥ 1. Only valid damage is "dealt"; zero damage is not a deal event (418.1.e).
- "Deal X for each Y" is **one** instance of damage (418.8).
- **Prevent** (438):
  - A delayed replacement that reduces the next damage by the Prevent Value and decrements it. "All" is infinite.
  - Fully prevented damage counts as never dealt.
  - Combat assignment must account for prevention when computing lethal. "Prevent All" means nothing is ever lethal.

### 9.5 "Can't beats can", choices, optionality

- Prohibition beats permission (054). "Only" is exclusive (054.2). Restrictions beat mandatory requirements (355.17.b).
- "May" at the beginning of a trigger's effect is a finalization-time decision. Elsewhere it is decided on resolution (383.3.a).
- "Up to" and "any number" allow zero (355.13).
- Hidden-information outs: **128.6** (see §2.2).
- **New choices** (750–755):
  - Remake **all** remakeable choices: play locations, modes, destinations, targets. Not "as you play" choices or optional costs.
  - The new choices must be legal. If none are possible, the instruction is negated.
  - Restrictions persist.
  - Targeting effects re-trigger.
  - New costs are ignored.
- **Naming** (759–763): name a format-legal card; tokens can't be named. Tags must exist (763.1 gives the list).
- **Ignoring** (764–767): "ignore [ability] while [procedure]" treats it as inactive only for that procedure and only for the directed player.

### 9.6 Other game actions (quick reference)

| Action | Rule | Key details |
|---|---|---|
| Draw | 414 | From the top of the Main Deck. If short: draw as many as possible, Burn Out, then draw the rest. |
| Exhaust / Ready | 415–416 | Can't exhaust the exhausted (so an exhaust **cost** can't be paid). Readying the ready does nothing. Awaken readies everything you control. |
| Recycle | 417 | To the bottom of the owner's corresponding deck. Multiple cards to the Main Deck → random order; to the Rune Deck → owner's order. As an effect: as many as possible. "Recycle X from [zone]" doesn't target. |
| Deal | 418 | Combat assignment ≠ deal. Source: the effect, or the named unit (then not the spell). Abilities are sources in addition to their object. Combat damage source = the opposing units. |
| Heal | 419 | Any clearing of damage is healing. |
| Play | 420 | See §5.3. |
| Move | 421, 447 | See §6. |
| Hide | 422 | See §8.1. |
| Discard | 423 | Hand → trash without executing text. The discarder chooses (may use private info). As an effect, as many as possible; the excess is negated. |
| Reveal | 425 | Temporary public state. |
| Counter | 426 | See §5.6. |
| Buff | 427 | See §8.2. |
| Banish | 428 | To banishment. Not a kill, not a discard. Linked "banished by this" references are instance-scoped. |
| Kill | 429 | Board → trash only (origin must be the board). Active (instruction or cost) or Passive (lethal or state). Own-death triggers are pending before the move. |
| Add | 430 | Immediate. |
| Channel | 431 | Ready by default. |
| Burn Out | 432 | See §10.2. |
| Double / Swap | 433–434 | See §9.1. |
| Attach / Detach | 435–436 | See §9.3. |
| Predict | 437 | Look at X (default 1), recycle any number, put the rest back on top in any order. Never burns out. |
| Prevent | 438 | See §9.4. |
| Replace | 439 | Create a token in place of a card or token, **inheriting all effects and statuses and identity for references**. The replaced card goes to banishment ("Replaced", not "Banished"). A replaced token ceases to exist. "Swap back" restores the original with current statuses. Used by the Brush battlefield token and by player removal. |
| Create | 440 | Directly into the zone. Defaults: permanents anywhere they could be played; spells on the chain; runes at base; legends in the Legend Zone; battlefields in the Battlefield Zone. The owner is the creator. Created battlefields are uncontrolled. Duration-bound creations cease when the duration ends. Linked deck-building-defined objects: only one may exist at a time. |
| Burn | 441 | Top of Main Deck → trash. Burns out if short. |
| Empower / Disempower | 442–443 | Status; see Empower. |
| Skip | 444 | Replacement with nothing. Works for events, phases, steps, and turns. Skipped things trigger nothing. |
| Pay | 445 | See §5.1. |
| Copy | 446 | Copy layer. |

---

## 10. Game end, burn out, concession, additional turns, modes of play

### 10.1 Game end and draws

- **Win conditions:**
  - points ≥ Victory Score **and** strictly the most points, checked at cleanup step 1 (194.2, 323.1, 474);
  - an effect says you win;
  - you are the last player remaining (195).
  - The game ends immediately when a player wins (196).
- **Ties at or above the Victory Score:** play continues until someone has strictly more in a cleanup (194.2.b).
- **Losing:**
  - an effect makes you lose → you are removed immediately (195.1);
  - concession (649–652).
  - There is **no deck-out loss**: an empty deck causes Burn Out instead.
- **Draws:** the core rules define **no drawn-game outcome**. Only 488.5.a ("If no player won a game…") implies a game can end without a winner, presumably via tournament procedures (time limits) that are outside this document. See ambiguities.

### 10.2 Burn Out (432)

- Triggered when a player must move more cards out of their Main Deck than it holds (draw, burn, put into trash…).
- Look and reveal effects **don't** burn out; they look at as many as possible (432.1.c). Neither does Predict (437.4.a).
- Burn Out is a **replacement effect** (432.5). Sequence:
  1. Do as much as possible.
  2. **Recycle your trash into your Main Deck** (randomized).
  3. **Choose an opponent to gain 1 point.**
  4. Complete the rest of the action.
- With an empty deck and an empty trash, burn out repeats.
  - Points gained after the first Burn Out in such a sequence **can't be replaced or prevented**.
  - If those points push an opponent to ≥ Victory Score with the most points, that opponent **wins immediately, without waiting for a cleanup** (432.3.c.1).
- In the Draw Phase, after burning out, the player still draws 1 (315.4.b.2).

### 10.3 Modes of play (483–491)

A mode defines: number of players, formation, Victory Score, battlefield count, setup changes, format, first-turn process, and unique rules (485).

| | **1v1 Duel** (487) | **1v1 Match** (488) | **FFA3 Skirmish** (489) | **FFA4 War** (490) | **2v2 Magma Chamber** (491) |
|---|---|---|---|---|---|
| Players | 2 | 2 | 3 | 4 | 4 (2 teams) |
| Victory Score | 8 | 8 | 8 | 8 | **11** (shared team score) |
| Battlefields brought | 3 each | 3 each | 3 each | 3 each | 3 each |
| Battlefields in play | 2 (one per player) | 2 | 3 | 3 | 3 |
| Selection | each **randomly** selects 1; the others are removed; placed simultaneously | each **selects** (chooses) 1; the others are set aside; placed simultaneously | each randomly selects 1 | the **first player's battlefields are removed**; each other player randomly selects 1 | as FFA4 |
| Format | Bo1 | **Bo3** (optionally Bo5) | Bo1 | Bo1 | Bo1, team wins or loses together |
| First-turn process | the second player channels **+1 rune** in their first Channel Phase | same as Duel | the **first player skips their first draw**; the **last player channels +1 rune** | same as FFA3 | same as FFA3 |

Match details (488.5–488.6):
- A battlefield used in a game that someone **won** is removed for the rest of the match. A new one is chosen from the set-aside battlefields.
- If no one won, the battlefields may be reused.
- Bo5: in games 4–5, a removed battlefield may be re-presented, but only once all of yours have been presented at least once, and at most twice per match.

**Multiplayer-specific rules:**
- Combat is strictly 2-player. Third parties can't move to or play units at battlefields with staged or ongoing combats they're not in. Forced plays go to base; forced moves recall (449.2.a, 449.2.c, 464).
- Can't move to a battlefield with units of 2 other players (451.2). An illegal 3-player battlefield state is checked at play legality (358.3 example).
- Turn order: seat order clockwise from the first player (115.1.b).
- Triggers and simultaneous actions are ordered from the Turn Player in turn order. Priority passes in turn order (338.1.b.1). All players must pass in sequence for resolution.
- Focus passes in turn order during showdowns, so **all** players, including those not in the fight, get Focus in a showdown.
- Burn Out: the burning-out player picks which opponent gains the point.

**2v2 unique rules (491.8):**
- Turn order **alternates teams**: A1, B1, A2, B2. Allies seated across → clockwise. Allies adjacent → pass across the table.
- A teammate may play spells and abilities **during the ally's turn**, including non-Action ones, when the Turn Player **invites them using their own priority** (316.5.b.1, 491.8.a). See ambiguities.
- Scoring: each battlefield can be scored **once per team per turn**. Battlefields controlled by a teammate during the Turn Player's Beginning-Phase **Scoring Step** are disqualified from being scored by that team that turn (315.2.b.3, 471.1.a, 491.8.b.1). Example: you can't have your ally retreat and then conquer their battlefield.
- **Control is not shared.**
  - You can't hide at a teammate's battlefield.
  - You can't standard-move a teammate's units.
  - Battlefields occupied by teammates are invalid move destinations (449.2.b).
- **Points are shared**: same total; gains and losses apply to the team; "gain/lose points" checks look at the team (491.8.d).
- **"Friendly"** includes the teammate's objects (491.8.e, 740.1.a).
- Hands are private. Players may voluntarily show their hand to anyone, including their teammate, but that is not a Reveal (491.8.f).
- **Final point:** you must score every battlefield that turn, except those occupied by your ally during that turn's Beginning-Phase scoring step (491.8.g).
- Teammates can't use the same Champion Legend or the same battlefields (491.8.h–i).
- XP is **not** shared (732).
- Concession or loss of one player loses for the whole team. A win by one is a win for both (491.6.a).

### 10.4 Concession and removal of a player (649–652)

- A player may concede at any time and is removed.
  - If one player remains, they win.
  - Teammates of the conceding player also lose and are removed (651.4).
- **Removal procedure** if the game continues (652):
  1. **Banish** all permanents, runes, and facedown cards they control **and** all they own.
  2. Remove their battlefield if it is in use. **Replace** it with a token battlefield with no abilities. Units and hidden cards there stay. Its continuous effects stop immediately.
  3. Remove all cards they own from the game.
  4. **Counter** all spells and abilities they control.
  5. Continue:
     - if they were the Turn Player, the next player in turn order takes the turn;
     - if they had Focus, the next player gets it, and if everyone has now passed, the showdown ends;
     - if they had Priority, the next player gets it, and if everyone has now passed, the newest chain item resolves.

### 10.5 Additional turns (734–738)

- "Take a turn after this" inserts an extra turn for that player right after the current one. It doesn't change turn order.
- Several additional turns queue in the order the generating effects occurred. Each later-resolving insertion goes immediately after the current turn, which puts it ahead of earlier insertions (738 example: `[A > B* > D* > B > C > D]`).
- Engine: a `VecDeque<TurnEntry{player, additional: bool}>` with insert-at-front semantics.

---

## 11. Engine-relevant ambiguities, edge cases, and hidden information

### 11.1 Ambiguities, gaps, and possible contradictions

These are questions the text leaves open, as they were met while reading it. How the engine plays each is in its scenarios and, for a card, in [card-rulings.md](card-rulings.md).

1. **Cleanup step numbering gap (323, 317.2, 468.1):** the normal cleanup has step 3 → 3a only. Special cleanups insert 3c/3d/3e. **There is no 3b.**
   - Order assumption: 3a (kill lethal) then 3c (heal), so lethal-damaged units die before healing. This is the natural reading; confirm.
   - The relative order of the end-of-turn 3d ("this turn" effects expire, which can lower Might) and 3a is also important. Since 3a precedes 3d, a unit whose +Might "this turn" expires **after** healing (3c) doesn't die from damage, because damage was already healed. Intentional, but worth tests.
2. **Expiration Step loop (317.2.f):** "If any items underwent the FEPR process, return to the start of the Expiration Step." It doesn't say whether the **Ending Step** triggers can fire again, or how to prevent infinite loops (for example an effect that triggers on healing each time). The engine needs a loop guard and a defined semantics. Proposed: repeat only the Expiration Step.
3. **Combat damage step "skip the FEPR process and cancel any outstanding tasks" (467.3):** contradicts 468.2's reminder to "resolve any items on the chain from dealing combat damage". The likely intent: after damage is dealt, triggers from damage go on the chain but are handled after the Combat Cleanup. "Cancel any outstanding tasks" might mean the normal cleanup that dealing damage would queue is replaced by the Combat Cleanup. Needs a ruling. Proposed engine behavior: after simultaneous damage, don't open priority; run the Combat Cleanup (with 3a lethal kills, 3c heal, 3d recall); then FEPR all pending triggers; then determine the result.
4. **"Tie" handling (468.1.a.2, 468.3.d):** attackers are recalled if defenders remain. A "No Result" with both players remaining (which restages showdown and combat) seems reachable only if the recall was prevented or new units arrived. Recall "cannot be prevented by move restrictions" (458.3), but replacement effects could still alter it. Edge case for tests.
5. **Defender conquering (468.5.e):** if the defender didn't control the battlefield (possible after control loss, in multiplayer, or after a control change) and wins or ties, they "establish control" and may **Conquer**. That is a legitimate but surprising path for a non-turn player to score on an opponent's turn. Also, a non-combat showdown or combat on an opponent's turn can make the *non-turn* player conquer. The Final Point rule then says "scored every battlefield **this turn**" for that player. Clarify.
6. **Hide timing vs Showdown Open (811.1.b vs 411.1.a, 144.1):** Hidden says "on your turn during an Open State". Hide is a discretionary action, and discretionary actions are defined for Neutral Open (411.1.a). Can you hide during a Showdown Open state with Focus? Probably **no**, since 308.1.a limits the showdown to Action/Reaction cards and abilities and Hide is neither. Needs confirmation.
7. **Hidden "Beginning on the next turn":** this is any subsequent turn, including opponents' turns and Additional Turns. It also means the card can be played from facedown at Reaction speed on the opponent's turn, outside showdowns, in a Neutral Closed state. But in a **Neutral Open** state on the opponent's turn the non-turn player has no priority, so a facedown card can only be played when the player has priority: closed states, or showdown Focus. Engine: Reaction timing ≠ a priority grant.
8. **Rune Deck count visibility:** 108.4.d declares the Main Deck count public, but 108.5 doesn't state that the Rune Deck count is public. It is likely public (it is derivable from runes on the board, since 12 is fixed, unless runes are recycled or created). Treat it as public; flag it.
9. **Rune Pool visibility:** not stated. A physical tracker is optional (166.3). Recommend treating it as public. It is derived from public actions anyway, except the order of Add activations.
10. **Facedown privacy wording:** 107.3.f says facedown cards are Private. 128.4 says the **controller** of a board card can look. The owner of a facedown card controlled by another player (for example after a control change of the card) can't look. Implement per controller.
11. **Mulligan set-aside cards:** privacy isn't specified. Presumably private to the owner (it is a hand-derived set). The number set aside is observable.
12. **1v1 Match battlefield selection (488.5):** "each player **selects**" (not "randomly") and places them simultaneously. That is a simultaneous hidden choice, which the engine must support (commit-reveal). In Duel/FFA the selection is random.
13. **"Battlefield Count: 2" in 1v1 vs. "Each player provides three…Only 1 will be used"** — consistent (2 total), but the per-player pool is 3 for deck validation in all modes, including FFA4 and 2v2 where the first player's battlefields are unused.
14. **Main Deck size and Chosen Champion:** "at least 40 cards: A Chosen Champion Unit, as well as Units, Gear, and Spells" implies the champion counts toward 40. The champion starts outside the deck, so the shuffled Main Deck is ≥39. Confirm.
15. **No maximum deck size** is stated, and **no hand size limit** exists.
16. **Legion "another card" vs glossary "another Main Deck card":** per 052, tokens played (for example a token unit played via an effect) don't satisfy Legion, and neither do hidden cards being hidden (Hide is not Play). Playing a card from facedown does count.
17. **Stun expiry:** 424.1.a.2 says stun is removed at step 3d of the end-of-turn cleanup (together with "this turn" effects). It doesn't say whether stuns applied by an opponent during *their* turn persist through your turn. By the rule, every end-of-turn cleanup clears all stuns, so a stun never survives a turn boundary.
18. **Awaken readies "all Game Objects they control that are able to be readied"** includes runes, units, gear, and legends. Attached gear keeps its own status (719.4), so attached exhausted equipment also readies, since the controller of the equipment readies it. Battlefields? They are game objects, but there is no rule about battlefields exhausting. Assume they are never exhausted unless an effect says so.
19. **Activated-ability timing for runes and legends:** 381 restricts all activated abilities to the controller's Main Phase, Open State, unless they have Action/Reaction. Basic rune abilities are Reaction, so they are usable anytime costs must be paid or with priority. Legend abilities without Action/Reaction follow 381.
20. **Spells on an opponent's turn:** spells need Action (in showdowns) or Reaction (closed states) on others' turns (806, 813). A non-turn player in a **Neutral Open** state never has priority, even with Reaction cards. They can only respond once a chain exists.
21. **Priority after finalizing your own item (337.4, 340.4):** the controller of the newest item gets priority first, so the active player can stack multiple Reactions before opponents respond. Engine must implement this (similar to MTG).
22. **Focus passing in a multiplayer showdown:** Focus cycles through **all** players in turn order, not just combatants. 347.2.a: "If all Players have passed once in sequence, the Showdown ends." It is unclear whether "in sequence" resets after any player acts. Proposed: the pass streak resets on any play, like priority.
23. **Combat chain triggers ordering (466.2.d.1)** "attacking player first, then all non-Defender players in turn order, then defending player" — in a 2-player game this is just attacker, then defender. Note that with "first placed = finalized first, resolves last", the **defender's triggers resolve first**.
24. **Triggered ability target choice timing:** the targets of a trigger are chosen on its finalization (403.2), not on trigger. Since items are finalized oldest-first, the order of placement matters for information.
25. **Conquer during the Ending Phase** (for example Thrill of the Hunt): delayed "end of turn" effects aren't created (359.3.e.16). Engine: track "ending step started".
26. **Control loss timing:** control is lost only in an **Open** state (323.5). Units leaving during a chain don't lose control until the chain resolves.
27. **Contested can't be referenced by effects** (190.3.d), but it drives staging. Keep it as internal-only state that card scripts can't query.
28. **Lethal damage with modified thresholds (142.4.c)** interacts with combat assignment "minimum lethal" (467.2.c.4). Example: Elder Dragon makes 1 damage lethal for enemy units with your damage. So the assigner can only assign 1 to each, unless all units are already assigned. This is a big gameplay effect; test it.
29. **"Units cannot have more damage assigned than minimum lethal unless no further units remain"** — with Backline, a unit with Backline is "remaining" but invalid until others are done. The interaction is straightforward if implemented as an ordered queue.
30. **Damage assignment on "unit cannot be dealt damage"** — exempt from mandatory assignment (467.2.c.10). Can damage still be assigned to it voluntarily (wasting damage)? Unclear. It can't be lethal, so the "no overkill unless no units remain" rule may forbid any assignment until it is the only remaining unit.
31. **Deathknell removal (808.1.d.1) vs pre-processing (383.2.c.3.a):** both say a replaced death causes no trigger. 808.1.d.1 says "removed from the chain", which implies it was placed first. Engine: place the trigger as pending before the zone move, then remove it if the move doesn't result in the trash.
32. **Tokens dying:** they go to the trash, then cease to exist (186.1). Death triggers still see the kill. "Cards in trash" counts are never affected.
33. **Gear tokens and recycling:** a token gear "recycled to the Main Deck" ceases to exist (185.2.e plus 186.1).
34. **Simultaneous win at cleanup step 1:** if two players reach the Victory Score with equal points, nobody wins (194.2.b). If a burn-out chain gives a point to a player, the win is immediate (432.3.c.1).
35. **2v2 "invite" mechanic:** "the Turn Player invites them using their own Priority" — the mechanism isn't specified: whether priority returns, and whether the teammate's play passes Focus. Proposed: the turn player transfers priority to the teammate for one discretionary action.
36. **Multiplayer combat with three players' units at a battlefield:** illegal by construction (358.3, 451.2). But control changes (Hostile Takeover) could produce three controllers at one battlefield? 190.3.a.2 applies Contested, and a combat can only be between two. Undefined; needs a ruling.
37. **"Turn Player chooses" among staged showdowns before combats (323.11 vs 323.12):** step 9 starts a showdown before step 10 checks combats, and step 9 only applies to battlefields **without** a combat staged. If both kinds exist, the showdown is chosen first. Then the state is no longer Neutral Open, so step 10 doesn't run in that cleanup.
38. **Gear with Deploy that becomes uncontrolled-battlefield located:** "When an opponent holds here, kill this" — "here" refers to the battlefield the gear is at.
39. **PDF artifacts:** the bullets in 053.1–053.4 render as "*" (in the web version, a garbled glyph). No semantic impact.
40. **Glossary (2026-07-16) is older than the rules (2026-10-09).** Prefer the PDF everywhere. The web core-rules page is verbatim identical to the PDF.

### 11.2 Player decision points (for the engine's decision API)

Every point where the engine must ask a player:

- **Setup:** battlefield choice (Match mode, simultaneous); mulligan selection (0–2 cards, in turn order).
- **Priority:** play a card or token, activate an ability, Standard Move (units plus destination), Hide (card plus battlefield), **pass**, or end turn (Neutral Open in the Main Phase).
- **Focus:** play an Action/Reaction card or ability, or pass.
- **Cleanup:** the Turn Player chooses which staged showdown or combat begins (323.11–323.12).
- **Playing:**
  - optional additional costs (Accelerate, Repeat, Show Off, generic "may … as additional cost");
  - modes; unit play location; move destinations; targets;
  - group subsets; split-damage targets;
  - Flow cost choice; alternate base-cost choice;
  - discount application order (356.4.e);
  - payment method (which runes to exhaust or recycle, which pool resources to use);
  - non-standard cost choices (which unit to kill, which card to discard) and their order.
- **Resolution:**
  - "may" instructions; split amounts; subset choices; legal-subset re-selection;
  - "choose an opponent"; Burn Out opponent choice;
  - Predict recycle choices and order; order of the Rune Deck recycle;
  - choices to ignore private-info instructions (128.6);
  - "Nth time" instance selection (383.1.b);
  - new choices (750).
- **Triggers:**
  - order of simultaneous own triggers;
  - "you may" at finalization;
  - paying trigger costs (may decline).
- **Replacement effects:**
  - order of multiple replacements on an object you control or affecting you;
  - optional "may" replacements;
  - ordering of simultaneous events for your replacements.
- **Combat damage:** assignment (attacker first, then defender), including Tank/Backline conflict choices.
- **Attachments:** detach order when the top-most card leaves.
- **Naming** a card or tag.
- **Concession** (any time, any player).

### 11.3 Hidden information situations (complete list)

1. **Hand contents:** private to the owner. The count is public (108.7). Teammates may voluntarily show (491.8.f).
2. **Main Deck order and contents:** secret to everyone, including the owner (108.4.e). The count is public.
3. **Rune Deck order:** secret (108.5.d). Count: likely public (see 11.1 #8).
4. **Facedown (hidden) cards at battlefields:** private to the **controller** of the facedown card (107.3.f, 128.4). Includes whether the card has gained Reaction (811.6.a). Revealed when it changes zones or the game ends (422.4).
5. **Cards looked at** (Predict, "look at the top N", Nocturne-style "as you look at"): private to the looking player; they stay in the secret zone (425.1.a.2, 437).
6. **Mulligan set-aside cards:** private, until recycled into the secret deck.
7. **The order of recycled cards** to the Main Deck bottom (randomized) is secret. To the Rune Deck the owner chooses the order, so the owner knows the bottom of their rune deck while opponents don't. That makes it effectively private to the owner (417.5.a).
8. **Discard selection** may use private info (423.1.a).
9. **Instructions on private/secret cards that specify a type or quality may be declined** (128.6). The opponent can't verify, so the engine must not leak whether a legal option existed.
10. **Battlefield selection in 1v1 Match:** a simultaneous secret choice until placed. Random selection in other modes is an RNG-hidden choice.
11. **Turn order determination:** random (115).
12. **Revealed** cards become temporarily public (425). The engine must model a "revealed until X" visibility overlay on cards in private or secret zones.
13. **Show Off from hand** reveals a hand card (832.1.c).
14. **Replacement effects that apply in secret zones** fire simultaneously with the look or reveal (370.1.c.1). That moment is when the card becomes known.
15. **Banishment:** public (108.6.e), even for cards used as "temporary holding". There are no facedown-banish rules. Facedown cards moved away are revealed (422.4).
16. **Players' Rune Pool contents:** unspecified (treat as public).
17. **XP:** public (729.2). **Points:** public (implicit).

### 11.4 Suggested engine invariants (derived)

- At most one chain. Pending items finalize FIFO; finalized items resolve LIFO; units, gear, and Add abilities resolve on finalization.
- No cleanup during resolution. No finalize or resolve during cleanup. Cleanups repeat until stable.
- After every zone change to or from a non-board zone, the object gets a new id and temporary modifications are cleared.
- A battlefield never has units of more than 2 players while a combat is staged or ongoing. In 2-player games, at most 2 by construction.
- Facedown zone occupancy ≤ capacity. A facedown card's controller equals the battlefield's controller after each cleanup.
- Each player's base contains only objects they control, or objects attached to those (after cleanup).
- Points ≥ 0. A battlefield is scored at most once per player (per team in 2v2) per turn.
- The Rune Pool empties at the start of every Main Phase (all players) and in end-of-turn cleanup step 3e.
- All "this turn" effects end at end-of-turn step 3d. All "this combat" effects end at combat end.
- Damage is healed for all units at end-of-turn 3c and in every Combat Cleanup 3c.
