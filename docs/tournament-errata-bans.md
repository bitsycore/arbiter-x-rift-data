# Riftbound: Tournament Rules, Errata, Bans, and Rules-Source Registry

Research date: 2026-12-09. Scope: everything around the Core Rules (CR) that a strict rules engine must know about: the official document set, how and how often it changes, tournament policy, ban lists, errata, and rulings. The Core Rules themselves: [core-rules-summary.md](core-rules-summary.md).

The links are in [RULES.md](RULES.md). The community archive `github.com/benediktwerner/riftbound-archive` is not published by Riot; use it only to compare versions. Card text and quotes from the rules are (c) Riot Games ([README](../README.md#notices)).

Abbreviations: CR = Core Rules, TR = Tournament Rules, OPL = Organized Play Level, RC = Regional Championship, Bo1/Bo3/Bo5 = best of 1/3/5. Set codes: OGS (Proving Grounds Origins supplemental), OGN (Origins), SFD (Spiritforged), UNL (Unleashed), VEN (Vendetta), RAD (Radiance).

---

## 1. Rules sources registry

The official hub is `https://playriftbound.com/en-us/rules-hub/`. The older domain `riftbound.leagueoflegends.com` serves the same articles. The hub page is server-rendered, so plain `curl` works; PDFs are hosted on `cmsassets.rgpub.io` (Sanity CMS). Riot does not print version numbers on documents. The only identifier is the "Last Updated" date in the PDF header. Community sites call the CR updates "RUP1..RUP5" (riftbound.gg uses the label "RUP4" for 2026-07-16), but that label is not official.

### 1.1 Current official documents (as of 2026-12-09)

| ID | Title | URL | Version (header date) | Effective | Notes |
|---|---|---|---|---|---|
| CR-2026-10-09 | Riftbound Core Rules (PDF, 142 pp.) | https://cmsassets.rgpub.io/sanity/files/dsfx7636/news_live/5c7946f7c3b8c6e0faff85ab6dadc6d2e721ea94.pdf | 2026-10-09 | 2026-10-16 | Current CR. Radiance update. |
| TR-2026-10-09 | Riftbound Tournament Rules (PDF) | https://cmsassets.rgpub.io/sanity/files/dsfx7636/news_live/861752822d217edf37d9febaeaf77a7d924c1bb6.pdf | "October 9, 2026" | 2026-10-16 | Current TR. |
| LEGAL-STD | Constructed Format Legality (section on the hub page) | https://playriftbound.com/en-us/rules-hub/ | "Last updated: November 23, 2026" | 2026-11-23 | Standard ban list. Lives only as HTML on the hub. |
| LEGAL-2V2 | 2v2 Constructed Legality (section on the hub page) | same | "Last updated: November 23, 2026" | 2026-11-23 | 2v2 ban list. |

### 1.2 Core Rules version history

| Version (header date) | Associated set | Patch-notes article (published) | Effective date | Source |
|---|---|---|---|---|
| 2025-06-02 | Origins (pre-launch) | none (initial release) | at release | community archive |
| 2025-10-01 | Origins | "Riftbound Core Rules: Patch Notes" (2025-10-24) https://playriftbound.com/en-us/news/rules-and-releases/riftbound-core-rules-patch-notes/ | on publication | community archive |
| 2025-12-01 | Spiritforged | "Spiritforged Patch Notes" (2025-12-05) https://playriftbound.com/en-us/news/rules-and-releases/riftbound-core-rules-spiritforged-patch-notes/ | 2025-12-12 | community archive |
| 2026-03-30 | Unleashed | "Unleashed Patch Notes" (2026-03-30) https://playriftbound.com/en-us/news/rules-and-releases/riftbound-core-rules-unleashed-patch-notes/ | With Unleashed legality: China 2026-04-10, rest of world 2026-05-08 (from TR 2026-03 601.3.c.4) | community archive |
| 2026-07-16 | Vendetta | "Core Rules: Vendetta Patch Notes" (2026-07-17) https://playriftbound.com/en-us/news/announcements/core-rules-vendetta-patch-notes | 2026-07-24 | riftbound.gg PDF `Riftbound-Core-Rules-RUP4-July-16-2026.pdf` (same bytes as the archive copy) |
| 2026-10-09 | Radiance | "Core Rules: Radiance Patch Notes (Effective October 16, 2026)" (2026-10-09) https://playriftbound.com/en-us/news/announcements/core-rules-radiance-patch-notes-effective-october-16-2026/ | 2026-10-16 | official hub PDF |
| (planned) | Legacy (set 6) | announced in the Radiance patch notes | Legacy launch 2027-01-29, pre-rifts 2027-01-22 to 2027-01-28 | "complete reformat" of the rules documents plus a card templating overhaul |

Data-quality note: the community archive copy of the 2026-10-09 CR has the header "Last Updated: 2026-06-18". Its content matches the official 2026-10-09 PDF (Deploy and Show Off are present). Treat PDF header dates as fallible. Key the registry on content hash plus the publication article, not only on the header.

### 1.3 Tournament Rules version history

| Version | Changelog article | Effective | Source |
|---|---|---|---|
| v1.1 (2025, undated) | "Riftbound Organized Play" overview (2025-07-28) https://playriftbound.com/en-us/news/organizedplay/riftbound-organized-play/ | at publication | community archive |
| 2025-12 | none found | n/a | community archive |
| 2026-01-30 | "Tournament Rules January Update" https://playriftbound.com/en-us/news/announcements/tournament-rules-january-update/ (full text inline in HTML) | on publication | official |
| 2026-03-30 | "March 2026 Tournament Rules Update & Changelog" https://playriftbound.com/en-us/news/announcements/march-2026-tournament-rules-update--changelog/ | on publication | official PDF `d77651bc...pdf` |
| 2026-04-29 | "April 2026 Tournament Rules Update & Changelog" https://playriftbound.com/en-us/news/announcements/april-2026-tournament-rules-update-changelog/ | on publication | official PDF `e7086661...pdf` |
| 2026-07-16 | "July 2026 Tournament Rules Update & Changelog" (2026-07-17) https://playriftbound.com/en-us/news/announcements/july-2026-tournament-rules-update-changelog/ | 2026-07-24 | official PDF `503da656...pdf` |
| 2026-10-09 | "October 2026 Tournament Rules Changelog" https://playriftbound.com/en-us/news/announcements/october-2026-tournament-rules-changelog/ | 2026-10-16 | official PDF `86175282...pdf` (current) |

Riot has announced a TR companion document that will explain the philosophy and intent behind each rule (October 2026 changelog). It has not been published yet.

### 1.4 Errata documents

| Batch | Article (published) | PDF | Cards |
|---|---|---|---|
| Origins | https://playriftbound.com/en-us/news/rules-and-releases/riftbound-origins-card-errata/ (2025-10-28) | `5bcbb23c...pdf` ("Last Updated: 2025-10-21") | 31 OGN |
| Spiritforged | https://playriftbound.com/en-us/news/rules-and-releases/riftbound-spiritforged-errata/ (2026-01-14) | `44d1c3c1...pdf` | 3 OGN + 13 SFD |
| Unleashed | https://playriftbound.com/en-us/news/rules-and-releases/unleashed-errata-updates/ (2026-04-03) | none linked | 2 SFD + 6 UNL |
| Vendetta | https://playriftbound.com/en-us/news/announcements/vendetta-errata-updates (2026-07-23) | none linked | 3 SFD + 2 UNL + 3 VEN |
| Radiance | https://playriftbound.com/en-us/news/announcements/radiance-errata-updates (2026-10-09) | none | 4 RAD |

### 1.5 Ban-list announcements

| Announcement (published) | URL | Effective |
|---|---|---|
| Announcing Riftbound's First Bans (2026-03-30) | https://playriftbound.com/en-us/news/announcements/announcing-riftbounds-first-bans/ | 2026-03-31 |
| July Ban List Updates (2026-07-17) | https://playriftbound.com/en-us/news/announcements/july-ban-list-updates/ | 2026-07-24 |
| September Ban List Updates (2026-09-15) | https://playriftbound.com/en-us/news/announcements/september-ban-list-updates-effective-september-18-2026/ | 2026-09-18 |
| Radiance Ban List Updates (2026-11-13) | https://playriftbound.com/en-us/news/announcements/radiance-ban-list-updates-effective-november-23-2026 | 2026-11-23 (regional exceptions, see section 4) |

### 1.6 FAQs and rulings

| Title (published) | URL | Status |
|---|---|---|
| Riftbound Origins FAQ (2025-10-16) | https://playriftbound.com/en-us/news/rules-and-releases/riftbound-origins-faq/ | Declared obsolete; retired 2025-11-04 once the CR, patch notes, and errata absorbed it |
| Riftbound Spiritforged FAQ (2026-01-14) | https://playriftbound.com/en-us/news/rules-and-releases/riftbound-spiritforged-faq/ | Includes a CR rule change (Deflect, CR 735.1.c at the time) and errata previews |
| Unleashed Rules FAQ and Clarifications (2026-04-29) | https://playriftbound.com/en-us/news/rules-and-releases/unleashed-rules-faq-and-clarifications/ | Folded into CR 2026-07-16 |
| Vendetta Rules FAQ and Clarifications (2026-08-14) | https://playriftbound.com/en-us/news/rules-and-releases/vendetta-rules-faq-and-clarifications/ | Folded into CR 2026-10-09 |
| Radiance "Unique Radiance Interactions" (inside the patch notes, 2026-10-09) | Radiance patch-notes URL above | Called "a collection of official rulings" |
| Radiance Rules FAQ and Clarifications (2026-10-26) | https://playriftbound.com/en-us/news/organizedplay/radiance-rules-faq-and-clarifications/ | Current |
| Preparing for the Radiance Pre-Rift (2026-10-12) | https://playriftbound.com/en-us/news/announcements/preparing-for-the-radiance-pre-rift/ | Mini FAQ (Neeko errata preview, Encore ruling, sealed rules summary) |

### 1.7 Event-specific policy and other relevant articles

| Title (published) | URL | Relevance |
|---|---|---|
| Regional Championships: Competitive Integrity & Prizing (2026-10-15) | https://playriftbound.com/en-us/news/organizedplay/regional-championships-competitive-integrity-prizing/ | Open decklists required at RCs; no random winner after time; tactical game concessions allowed but not on a match-deciding game |
| Regional Championship NA Rules Update (2026-11-23) | https://playriftbound.com/en-us/news/organizedplay/regional-championship-na-rules-update/ | Event addendum: no notes during decklist review; graded late-decklist penalties; concession clarification |
| Testing Start of Game Rules (2026-10-15) | https://playriftbound.com/en-us/news/organizedplay/testing-start-of-game-rules/ | Experimental setup and go-second compensation variants. Decision is due with the Legacy patch notes. |
| Riftbound World Showcase (2026-11-05) | https://playriftbound.com/en-us/news/organizedplay/riftbound-world-showcase/ | Three-deck Swiss format (Deck A, B, C), Bo3 |
| Riftbound 2027 Premier Play / Local Play (2026-10-26) | https://playriftbound.com/en-us/news/organizedplay/riftbound-2027-premier-play/ | 2027 event structure (7+7 Swiss rounds plus a top cut at Regionals) |
| Deckbuilding Primer (2025-07-28) | https://playriftbound.com/en-us/news/rules-and-releases/deckbuilding-primer/ | Introductory deckbuilding guide (not normative) |
| Riftbound Roadmap 2026-2027 (2026-08-05), August 2026 State of the Game (2026-08-03) | https://playriftbound.com/en-us/news/announcements/riftbounds-latest-2026-roadmap/ | Set calendar, rotation in 2028+, a future non-rotating format |

### 1.8 Third-party mirrors (non-authoritative)

- riftbound.gg `/rules/`, `/rules/tournament-rules/` (verbatim TR 2026-10-09), `/rules/banned-cards/`, `/rules/errata/` (67 cards with current text, matching the official count). The riftbound.gg "How to Play" summary still cites CR 2026-07-16, so it is stale.
- Community archive github.com/benediktwerner/riftbound-archive: every CR and TR version as text. This is the only source we found for pre-2026 TR versions and for the 2025 CR PDFs.

### 1.9 Precedence chain (normative, from the documents)

1. Card text supersedes the CR (CR 001-002, "Golden Rule"). "Can't beats can" (CR 054).
2. For competitions, the TR supersedes the CR (TR 104.1).
3. Event-specific addenda supersede the TR (TR 104.3). Examples: RC NA rules, open decklists, alternate legal battlefields (TR 601.1.d).
4. An FAQ supersedes the current CR where they differ, until the next CR is released (Radiance FAQ preamble).
5. The English version supersedes translations (TR 104.2). Errata are tracked as English "Watcher" wordings (TR 420.2); some errata change only the English text.

---

## 2. Rules changelog and rate of change

### 2.1 Cadence

| Stream | Events, 2025-10 to 2026-12 | Typical trigger |
|---|---|---|
| CR updates | 5 (2025-10, 2025-12, 2026-03, 2026-07, 2026-10), roughly every 3-4 months | Every set release. Published about 1 week before it takes effect. |
| TR updates | 6 (2025-12, 2026-01, 2026-03, 2026-04, 2026-07, 2026-10) | Set releases plus ad hoc cleanup |
| Errata batches | 5 (one per set), 67 cards in total | Released with or shortly after the CR update |
| FAQs | 5 (one per set, about 2-4 weeks after release) | Clarifications, sometimes rule changes |
| Ban waves | 4 in 8 months (2026-03, 2026-07, 2026-09, 2026-11) | Metagame. From 2027 there are fixed windows (see section 4). |

Riot states that CR changes and errata are never balance levers; bans are the only balance tool (First Bans article; Radiance patch notes).

### 2.2 Rule-number churn between CR versions

Computed from the archive texts with a rule-number parser (`added`/`removed` counts are dominated by renumbering):

| From -> To | Numbered rules | Added | Removed | Same number, text changed |
|---|---|---|---|---|
| 2025-06-02 -> 2025-10-01 | 1364 -> 1616 | 1082 | 830 | 153 |
| 2025-10-01 -> 2025-12-01 | 1616 -> 1794 | 594 | 416 | 252 |
| 2025-12-01 -> 2026-03-30 | 1794 -> 2011 | 1267 | 1050 | 567 |
| 2026-03-30 -> 2026-07-16 | 2011 -> 2292 | 672 | 391 | 489 |
| 2026-07-16 -> 2026-10-09 | 2292 -> 2412 | 554 | 434 | 595 |

TR churn is smaller: 734 -> 929 numbered rules over 6 versions, with 46-124 additions per version.

Conclusion: rule numbers are not stable identifiers across versions. Riot deliberately leaves numbering gaps (Spiritforged notes), yet every update still renumbers hundreds of rules, and the TR's references into the CR go stale. For example, TR 502.12 cites "CR 484.8.e" for 2v2 hand sharing, but the current CR has it at 491.8.f. Legacy (January 2027) will rewrite the CR from the ground up, so every rule number will change again.

### 2.3 Engine-relevant functional changes by CR version

Classification: **F** = functional change (engine behavior differs), **N** = new mechanic or system, **C** = clarification that codifies existing intended behavior (still matters if an engine implemented the older text literally).

**2025-10-01 (first patch, notes 2025-10-24)**
- F: Removed "Relevant Players" and the FFA invite mechanic. All players can always act in showdowns and chains.
- F: Triggered abilities that incur a cost on going to the chain (for example, Deflect) may be refused, and the ability then fails to finalize.
- N: Pending/finalizing and the FEPR chain process (Finalize, Execute, Pass, Resolve). Reflexive triggers ("then do this:").
- F: Attack and Defend triggers fire once per combat, on the first gain of the designation. This reverses the earlier FAQ.
- N: Cleanups repeat until nothing happens; "Special Cleanups" added.
- F: A player can't lose control of a battlefield while it is contested. "Surprise defense" codified.
- F: Move destinations are a required choice made when the item goes on the chain.
- C: Unavailable numbers are null, not 0 (Baited Hook example).
- F: Layers now loop until stable; dependency handling defined.
- C: "Nth time" triggers fire once even with simultaneous events. Triggers evaluate conditions at the object's destination.
- N: Delayed abilities; Damage, Deal, and Heal defined as actions; Bonus Damage formalized.
- C/F: Hidden costs [A]; Hidden cards gain Reaction when played face down; Zhonya's Hourglass replacement no longer restricted to its battlefield. Recall is not a move. Accelerate cost uses the unit's domain, or [A] if the unit has zero or several domains.
- Deckbuilding: no duplicate battlefields in a deck. In 2v2, partners can't share battlefields or Champion Legends.

**Spiritforged FAQ (2026-01-14), between CR versions**
- F: Deflect is paid once per time the target is chosen, not once per spell (CR 735.1.c revised text).

**2025-12-01 (Spiritforged, effective 2025-12-12)**
- N: Attach/detach, Equip, Quick-Draw (contains Reaction), Weaponmaster, Repeat, inactive text, Might Bonus, top-most card.
- F: Control of an ability on the chain is independent of its source object.
- C/F: Priority is exclusive; focus without priority grants no discretionary actions.
- F: Deathknell reworked (new cleanup and kill steps; remembers last-known info).
- N: Units may be played by default to the base or to a battlefield you control. Double and Swap are actions.

**2026-03-30 (Unleashed)**, the largest functional update
- N: XP resource, Hunt, Level, dependent keywords, the `[>]` marker; Legion reworked as a dependent keyword.
- N: Ambush and conditional permissive abilities. A chain item that fails the condition at "step 5: check legality" is undone.
- F: Winning: in a cleanup you need points >= Victory Score **and** more than any opponent. Exception: two or more points gained from burn-outs processed in sequence win immediately.
- F: Showdowns and combats are "staged" at contested battlefields. A non-combat showdown converts to a combat showdown in a cleanup.
- F: Combat resolution step reordered (heal and recall, then determine winner and "no result", then conquer).
- F: "You may" triggers became optional when they trigger (moved again in 2026-07). "[Do X] to [do Y]" makes X a cost paid on finalization.
- N: Replace, Create, Predict actions; action word backers; copy effects and copyable traits.
- N: HOT FEPR (Handle Outstanding Tasks, then FEPR). Finalization removed from cleanups.
- F: The Expiration Step loops if anything went through FEPR. End of Turn Phase renamed Ending Phase; Action Phase renamed Main Phase.
- F: Replacement effects: the controller orders them across simultaneous events; a replaced event inherits modifications.
- F: Battlefield control is locked by an ongoing combat or showdown (no longer by contested status), and can't be lost while an item is on the chain.
- N: Responsibility for game actions; linked instructions and abilities; referents; additional-turn queue; Prevent action; component-specific discounts apply first; Unique and Backline keywords; attaching to the current top-most card does nothing.

**2026-07-16 (Vendetta, effective 2026-07-24)**
- N: Empower/Empowered/Disempower, Flow, Burn, Skip, naming cards/types/tags, ignoring effects, untargetability, making new choices, cards with multiple types.
- F: Replacement effects that modify combat damage apply to the damage assignment.
- F: "Token" is an intrinsic category, not a supertype. Tokens can't stop being tokens; cards can't become tokens.
- F: Paying Energy or Power is always optional when instructed. If you don't pay, the instruction is ignored.
- F: [C] on multi-domain cards must be paid with power of the card's domains. Signature cards could previously use any domain.
- N: Applied costs. "When I die" abilities use last-known information like Deathknell. A delayed ability whose window has passed is not generated.
- N: Event definition; three new classes of replacement effect ("as X enters", "as" events, "then banish/recycle it").
- N: Bo5 battlefield reuse in games 4-5; battlefields from a drawn game may be reused.
- F: New cleanup rule removes contested status when the applier has no units there.
- C/F: Targeting: restriction-only references are not targets. Split-damage target trimming. Hidden targeting restriction applies per target.
- F: "You may" choice at the start of a trigger moved to finalization ("once each turn" means finalized once).
- C: Three meanings of "play" (game action = put on chain; trigger condition = resolve; other checks = finalized).
- N/C: 2v2 points are shared per team; battlefield control checked in the scoring step. Battlefield abilities that name a choosing player are controlled by that player. Counting targets; "activate" a named trigger; Accelerate as a delayed replacement effect.

**2026-10-09 (Radiance, effective 2026-10-16)**
- N: Deploy (gear at battlefields), Disarm (stacking attack trigger), Show Off (characteristics locked in when shown).
- F: Copy effects get their own first layer, and the other layers shift down.
- N: Copy action; additional deckbuilding decisions (Neeko).
- F: Units can't be attached; a non-unit that becomes a unit detaches.
- N: Layer calculation procedure per object, with simultaneous evaluation for mutual dependencies.
- N: "Pick" means a non-targeting choice; "choose" means target. Cards will be re-templated in Legacy.
- N: Conditional-clause scope; finalization-time "you" checks are about whether the action happened, not who did it.
- F: Making new choices: all choices are re-made and targeting triggers fire again.
- F: Pending chain items are not legal targets.
- F: 2v2 final point and scoring eligibility apply only during your own or a teammate's turn.
- N: Objects allowed multiple Empowered statuses ignore "only if not Empowered".
- F: Negated vs. ignored instructions. Only ignored (mistargeted) instructions cascade to later linked instructions.
- N: Mandatory requirements and restrictions.

**Announced next: Legacy (2027-01)**
- Complete reformatting of the CR and TR. Riot says it "won't change how Riftbound's mechanics actually work", but card templating changes ("choose" -> "pick" and more) mean large-scale text updates.
- The start-of-game and go-second compensation decision (section 3.10) will be announced in the Legacy patch notes.

### 2.4 TR changes that matter to an engine

| Version | Change |
|---|---|
| 2026-01 | Restructured; Watcher wording defined as the reference text |
| 2026-03-30 | Player "rewind" rules (509); judge rewinds return to before the action; warning-upgrade thresholds by OPL; recycled cards go to the deck bottom immediately (504.4); new "Forgetting to Ready" error |
| 2026-04-29 | Drawn game: same deck config, battlefields, and turn order for the next game (403.10, 406.1.b, 407.4); preconstructed decks with banned cards legal at casual OPL (601.2.d.2); low-OPL remedies use judge-random choices |
| 2026-07-16 | **Constructed sideboard size raised from 8 to 10** (601.1.c.1); trigger and public-info "acknowledge" requires communication; XP and floating Energy/Power tracking (415.4); Disciplinary Code (705); Vendetta added to Standard |
| 2026-10-09 | Gameplay-decision reversal limits (509.6); loops must be deterministic (505.2); observable-impact list extended (506.3.e.10-12); additional-turn state is public (502.4.b); "full round cycle" defined (702.1.e); battlefields can't be reused after a game loss once they were revealed (406.1.c); Neeko legends registered on the decklist (401.2.a); Radiance added to Standard |

---

## 3. Tournament rules relevant to an engine (TR 2026-10-09)

### 3.1 Competition types and OPL

- Types: Premier, Qualifier, Local (TR 201).
- OPL: Casual (low), Competitive (high), Professional (high) (TR 205). OPL changes penalty severity, reversal leniency (509.3 vs. 509.4), deck registration, sleeve requirements, and note-taking. An engine that adjudicates should take `opl` as a parameter.

### 3.2 Formats and match structure

- **Game modes** (CR 483-491, "Sanctioned Modes"): [core-rules-summary.md](core-rules-summary.md), section 10.3. Tournaments play 2v2 as best of three.

- **Competition formats** (TR 600):
  - Constructed Standard (1v1): Main Deck exactly 40 (including the Chosen Champion), 1 Legend, 12 runes, exactly 3 uniquely named battlefields (TR 402.1). Sideboard of 10 or fewer valid Main Deck cards (601.1.c). Copy limits (3 per name) apply across the Main Deck plus sideboard (403.3, 703.3.a.3).
  - Constructed 2v2: same deckbuilding plus a separate ban list (603). Team A/B seating; turn order alternates teams (603.7.a). A random method picks which team decides where in that order play begins.
  - Limited Sealed: 6 boosters, Main Deck at least 25 (602.4.a). Sealed 2v2: 8 packs shared per team (603.6).
  - Limited Draft: 3 boosters, pods of about 8, pass left/right/left, 39-card pool, Main Deck at least 20 (602.4.b).
  - Preconstructed sealed: event-provided precons, used as given (602.4.a.9).
  - Limited deckbuilding: domain identity is any 3 domains or 1 domain plus the legend's domains; any Champion Unit in identity can be the Chosen Champion; signature spells allowed if fully within identity; no copy limits; Unique does not apply; any number of basic runes and "blank" battlefields. With no Champion Legend and/or Chosen Champion, the player draws 1 card at the start of their first Beginning Phase each game (602.4.a.5.b, 602.4.b.6.b). Limited sideboarding may change identity, runes, legend, and champion (602.4.a.7.a), and is not restricted to 1-for-1 swaps (403.4).
- **Best-of**: most matches are Bo3 (404.2). Draws don't count toward the win goal; when time ends the player with more game wins takes the match, and equal wins make a draw (404.3-404.5). Bo5 is allowed for top cuts (CR 488.6.a).
- **Bo1 alternate setup** (406.1.h): legend placed, battlefield randomly selected, play-first decision, then sideboard "as if between games", then champion placed. Not used in limited Bo1 (602.3.g).
- **Play-first rule** (407): game 1 by an agreed random method (playoffs: the higher Swiss seed decides). Later games: the loser of the previous game chooses. After a draw, the previous order is kept.
- **Between-game state** (403.8-403.11, 406.1.b-c): restore the registered deck before each new match; no sideboarding after a draw or a game skipped by penalty; same battlefields after a draw; different battlefields after a penalty game loss that occurred post-reveal; a restarted game keeps the deck state.
- **Tiebreakers** (409): opponents' match-win %, then game-win %, then opponents' game-win %, then random.
- **Special events**: World Showcase uses three decks across Swiss segments (Deck A rounds 1-3, B 4-6, C 7-9). 2027 Regionals: 7 + 7 Swiss rounds and a Sunday top cut.

### 3.3 Deck registration

- Required at high OPL; optional at low OPL, where players are still expected to use the same deck (401.1).
- The decklist must unambiguously record the Champion Legend, battlefields, Main Deck including the Chosen Champion, Rune Deck, sideboard, and any additional deckbuilding choices (for example, Neeko's 3 legends) (401.2). It can't be changed after submission (401.3).
- Constructed: runes, legend, and battlefields are locked after registration. The Chosen Champion may change between games to any legal champion from the Main Deck or sideboard (403.4.a-b, 601.1.c.4).
- Decklists are private unless the event uses open decklists (401.5). Professional OPL normally uses open decklists; RCs require them. RC NA addendum: no note-taking during decklist review.
- Errors: illegal decklist = Game Loss plus minimal correction (703.3). Deck not matching the list or otherwise illegal at presentation = Deck Presentation Error, Warning, upgraded to Game Loss in many cases (703.4). The RC NA addendum gives a Match Loss at Pro OPL for a deck/list mismatch and graded late-submission penalties.

### 3.4 Time limits and end-of-round procedure

- Recommended 60-minute Swiss rounds (604.1). Single elimination should be untimed (604.2).
- **End of round in Swiss** (408.2): the active player finishes their turn, then **3 additional turns** are played (untimed). If the game is unfinished, a player with a **lead of 2 or more points** wins the game; otherwise the game is a draw. If time ends between games, no new game starts.
- **Timed single elimination** (408.4): finish the turn plus 3 turns. Then the player with the most points wins the game; if points are tied, more game wins takes the match; if still tied, **sudden death** to the next point (Final Point restrictions still apply). If tied between games: start a new game with 5 additional turns after the first player's turn, then sudden death.
- Time extensions: judge calls longer than 1 minute (412.2), deck checks (411.3.b), late arrival.
- The additional-turn count is public information that players must announce (502.4.b).
- "Round cycle" (206) and "full round cycle" (702.1.e) are the units used for remedies. Additional turns don't affect the round cycle.

### 3.5 Game-loss, match-loss, and draw conditions

- In-game draws come from the CR plus 505.6 (an unbreakable loop with no maintaining player is a draw) and the time procedures above.
- Penalties: Warning, Game Loss (applies to the erring player and teammates; simultaneous game losses for all players make the game a draw), Match Loss, Disqualification (701.2).
- Warning upgrades: the same category 3 times becomes a Game Loss. Any category totals 6 or more at Competitive OPL, or 5 or more at Professional OPL, become a Game Loss (702.1.b, 703.1.b). Tracking persists across the days of a multi-day event.
- Concessions and intentional draws are allowed at any time but can't be exchanged for anything (410). Refusing to play counts as conceding. RC policy: you may concede an inevitable loss, but you may not concede a game that would otherwise be a time draw, and you may not randomly decide a winner after time (703.10).
- Late to match: within 2 minutes = Warning plus extension; within 10 minutes = Warning (Game Loss at high OPL); later = Match Loss; no-show = Match Loss and drop (703.8).

### 3.6 Communication and hidden information

- Privacy levels come from the CR (128): public, private, secret, plus "derived" information (502.2). Players needn't help opponents with derived information; judges help with public information only (502.10).
- Public information also includes (502.4): turn player, phase/step, turn state, priority and focus holders, additional-turn state, rune pools, scores, current permanent state, chain contents with choices, and spells/abilities that resolved earlier in the turn with their sources.
- Derived information (502.5): which public cards were recycled, rune-deck order, and predictable consequences (for example, Shield).
- Players must acknowledge changes to public information they cause, communicate them, answer public-information questions honestly, and point out discrepancies (502.6-502.9). Bluffing about private information is allowed (502.11).
- 2v2 teammates may share private information, including showing their hands (502.12; CR 491.8.f).
- Accidental reveals: at high OPL, accidentally revealed private information need not be pointed out (424.4).
- Main Deck and trash order: recycled cards go to the deck bottom immediately (504.4).

### 3.7 Shortcuts, sequencing, and loops

- Shortcuts must be announced, can be interrupted (but not "to do nothing"), and opponents' shortcuts may not be assumed during resolution (503).
- Standard shortcuts (503.9):
  - Channeling or drawing implies passing through the Beginning Phase.
  - **Putting an item on the chain implies passing priority** unless the player says they keep it.
  - Announcing resolution-time choices early binds the player unless an opponent reacts.
  - Asking about resolution choices implies passing.
- Out-of-order sequencing is allowed if it gives no premature information (504).
- **Loops** (505): only fully deterministic loops of identical actions may be shortcut. Procedure: count the maintaining players; each chooses an iteration count in turn order; others agree or name a break point; the loop runs to the lowest count. A loop with no maintaining players that nobody breaks is a draw. Non-deterministic loops must be played out manually. A loop that doesn't change the game state, used while other actions exist, is cheating (stalling).

### 3.8 Triggered abilities and missed triggers

- The accountable player (the one who puts the trigger on the chain; for battlefields, depends on control) must acknowledge each trigger by the time it would have an **observable impact**, or the trigger is forgotten (506.3). There is a 12-item list of observable impacts, for example: changes points, runes, buffs, draws, ready/exhaust, moves, choices (even with a single legal choice), resource gains, or lethal-damage zone changes; non-lethal damage is not observable.
- "At the start of each player's first Beginning Phase" triggers may be acknowledged at any point during that turn (506.3.d).
- A forgotten trigger never goes on the chain but **still counts as having triggered** for "first time" or once-per limits (506.4-506.5, 702.2.d).
- Opponents need not point out your triggers (506.2) but must not rush the game to make you miss them (702.2.c).
- Missed Trigger remedy (702.2): No Penalty, or Warning if missing a mandatory trigger was advantageous. If the trigger was missed in a previous turn, continue playing. Otherwise the next opponent in turn order chooses to resolve it now or skip it.

### 3.9 Other game-play error remedies (relevant to digital validation and undo)

- Rewinds (701.5): a simple rewind (the last action) can be done by any judge and restores runes spent. Complex rewinds need the head judge; they reverse actions in sequence and pick unknown cards randomly from the candidates.
- Player-side reversals (509): at low OPL, take back the most recent action if no new action was taken. At high OPL, only immediate changes of choice, location, or target; never after the opponent had to reveal information showing the decision was an error. Runes just exhausted or recycled can always be undone before focus passes.
- Fixed remedies with time windows of one "full round cycle": forgetting to score (702.3), forgetting to draw (702.4), channeling too many or too few runes (702.6/702.7), overpayment and mispayment (702.8/702.9), drawing extra cards (702.12), facedown card errors (702.13), mulligan errors (702.14; more than 2 cards mulliganed lets the opponent pick cards to replace), forgetting to ready (702.15; readied objects don't trigger).

### 3.10 Experimental start-of-game variants (not yet in the rules)

Riot is testing these at non-premier events (2026-10-15 article). A decision is expected in the Legacy patch notes:

- Choose turn order **before** battlefield selection. Battlefields are placed face down, then sideboarding happens, then battlefields are revealed. In Bo1, each player sees their own random battlefield before sideboarding.
- The second player channels 3 runes (as now) **plus** one of: (A) starts at 1 point, (B) draws an extra card, (C) Predicts 1 before their first draw.

### 3.11 Digital-play relevance

- No official digital client is referenced in any document. The TR assumes paper play. Policies that map naturally to software include: acknowledgment of triggers (an engine auto-resolves them, so "missed triggers" become optional house rules), shortcut handling (auto-pass priority on chain placement), deterministic loop detection with iteration counts, public-information display requirements (502.4), the end-of-round turn counter, and the 2-point-lead adjudication.
- The Origins FAQ mentioned a future "Riftbound API" and "Watcher" (the official card-wording database). No public Watcher site existed as of 2026-12-09. Riot said in January 2026 that "plans are still in the works".

---

## 4. Banned and restricted lists

Riot uses outright bans only. **There is no restricted list**, and Riot says it has no plans for one (First Bans article). Bans apply to sanctioned constructed play.

### 4.1 Standard Constructed (1v1), current as of 2026-11-23: 15 cards and 7 battlefields

The cards and the day each was banned: [standard.txt](../packs/riftbound.cards/bans/standard.txt). When each wave was announced: section 1.5.

### 4.2 2v2 Constructed, current as of 2026-11-23: 16 entries and 7 battlefields

- Created 2026-07-24 as "the entire Standard ban list plus" **Master Yi, Wuju Bladesman** (Legend, OGS). Banned in 2v2 only; still legal in Standard.
- Riot says each later ban states whether it applies to both formats. The September and November waves applied to both. The hub's 2v2 section currently lists every Standard entry plus Master Yi.

### 4.3 Limited

- No ban list. Cards banned in constructed are legal in limited unless banned in that limited format (TR 602.1.b).

### 4.4 Exceptions and regional rules

- **Preconstructed exception** (TR 601.2.d.2, since 2026-04-29): at low OPL, a deck exactly matching a preconstructed product may include banned cards. Any change, including adding a sideboard, removes the exception.
- **Regional ban lists** (from 2026-11-23): regions not in set parity (Korea, Traditional Chinese regions) apply "the most recent banned list as of a set's release". The November 2026 wave does not apply there until Radiance releases in those regions. Some earlier-banned cards may be legal there until the matching sets release, and effective dates can vary by region.
- **Regional set legality** (TR 601.2.b): until release parity, card legality follows the official launch date in the event's region.

### 4.5 Ban policy and timing

- Criteria: overrepresentation; problems that grow over time; unhealthy play patterns.
- Riot avoids bans within 2 weeks of premier events.
- **From 2027, ban windows**: announcements only on the Friday 2 weeks before each Continental and the Friday 2 weeks after it. Bans take effect after a short delay (1 to 10 days so far).
- Unbans are possible ("we aren't making any promises"). Rotation of Standard starts in 2028; a non-rotating format is planned.
- Standard legality (TR 601.3): currently OGS, OGN, SFD, UNL, VEN, RAD (Radiance release 2026-10-23). Definition: "the most recent 5-8 sets", "the current year's sets plus the previous year's". Out-of-set collector numbers (for example 300/250) don't grant legality (601.2.c). Event addenda may change which battlefields are legal (601.1.d).

---

## 5. Errata

Source: the five official errata articles (section 1.4). There are 67 cards in total, matching the riftbound.gg count. Dates are article publication dates; errata take effect with the accompanying rules update or set release. Errata texts are English "Watcher" wordings. Three Origins errata (Portal Rescue, The Syren, Unforgiven) change only the English text. Card-name aliases used by databases: "Dark Child, Starter" = Annie, Dark Child (Starter legend); "The Boss" = Sett, The Boss; "Void Burrower" = Rek'Sai, Void Burrower; "Unforgiven" = Yasuo, Unforgiven. Symbols: [E] exhaust, [M] Might, [A] any-domain power, [C] this card's domain power, [S] the older Might symbol.

Note: the Spiritforged FAQ preview of Falling Star and Icathian Rain ended with "(You can choose different units.)". The errata article's final text drops that line.

Most errata are templating fixes: "banish then play", "up to", "this turn", "then do this:", and "to" cost syntax. Several are functional, though, and change engine behavior. Examples: Falling Star and Icathian Rain went from reflexive to up-front targets; Deathgrip's kill became a target rather than a cost; Neeko changed from "3" to "up to 3"; Elnuk Herd went from "another friendly" to "a friendly"; Jax went from hand-only to everywhere; Resonating Strike gained real Reaction timing; Tianna changed from "score" to "gain" points.

| Card | Set | Errata date | Old text | New text |
|---|---|---|---|---|
| Ava Achiever | OGN | 2025-10-28 | When I attack, you may pay [C] to play a card with [Hidden] from your hand here, ignoring its cost. | When I attack, you may pay [C] to play a card with [Hidden] from your hand, ignoring its cost. If it’s a unit, play it here. |
| Baited Hook | OGN | 2025-10-28 | [1][C], [E]: Kill a friendly unit. Look at the top 5 cards of your Main Deck. You may play a unit from among them that has Might up to 1 more than the killed unit, ignoring its cost. Then recycle the rest. | [1][C], [E]: Kill a friendly unit. Look at the top 5 cards of your Main Deck. You may banish a unit from among them that has Might up to 1 more than the killed unit and play it, ignoring its cost. Then recycle the rest. |
| Blind Fury | OGN | 2025-10-28 | [Action] (Play on your turn or in showdowns.)<br>Each opponent reveals the top card of their Main Deck. Choose one and play it, ignoring its cost. Then recycle the rest. | [Action] (Play on your turn or in showdowns.)<br>Each opponent reveals the top card of their Main Deck. Choose one and banish it, then play it, ignoring its cost. Then recycle the rest. |
| Clockwork Keeper | OGN | 2025-10-28 | As you play me, you may pay [C] as an additional cost. If you do, draw 1. | You may pay [C] as an additional cost to play me.<br>When you play me, if you paid the additional cost, draw 1. |
| Convergent Mutation | OGN | 2025-10-28 | [Reaction] (Play any time, even before spells and abilities resolve.)<br>Choose a friendly unit. Increase its Might until it equals the Might of another friendly unit. | [Reaction] (Play any time, even before spells and abilities resolve.)<br>Choose a friendly unit. This turn, increase its Might to the Might of another friendly unit. |
| Dark Child, Starter | OGN | 2025-10-28 | At the end of your turn, ready 2 runes. | At the end of your turn, ready up to 2 runes. |
| Dazzling Aurora | OGN | 2025-10-28 | At the end of your turn, reveal cards from the top of your Main Deck until you reveal a unit. Play it, ignoring its cost, and recycle the rest. | At the end of your turn, reveal cards from the top of your Main Deck until you reveal a unit and banish it. Play it, ignoring its cost, and recycle the rest. |
| Disintegrate | OGN | 2025-10-28 | [Action] (Play on your turn or in showdowns.)<br>Deal 3 to a unit at a battlefield. If this kills it, draw 1. | Action (Play on your turn or in showdowns.)<br>Deal 3 to a unit at a battlefield. If this kills it, do this: draw 1. |
| Dragon's Rage | OGN | 2025-10-28 | Move an enemy unit. Then choose another enemy unit at its destination. They deal damage equal to their Mights to each other. | Move an enemy unit. Then do this: Choose another enemy unit at its destination. They deal damage equal to their Mights to each other. |
| Dune Drake | OGN | 2025-10-28 | When I attack, give me +2 [M] if there is a ready enemy unit here. | When I attack, give me +2 [M] this turn if there is a ready enemy unit here. |
| Highlander | OGN | 2025-10-28 | [Reaction] (Play any time, even before spells and abilities resolve.)<br>Choose a friendly unit. The next time it dies this turn, recall it exhausted instead. (Send it to base. This isn't a move.) | [Reaction] (Play any time, even before spells and abilities resolve.)<br>Choose a friendly unit. The next time it would die this turn, heal it, exhaust it, and recall it instead. (Send it to base. This isn't a move.) |
| Karma, Channeler | OGN | 2025-10-28 | [Vision] (When you play me, look at the top card of your Main Deck. You may recycle it.)<br>When you recycle one or more cards, buff a friendly unit. (If it doesn't have a buff, it gets a +1 [M] buff. Runes aren't cards.) | [Vision] (When you play me, look at the top card of your Main Deck. You may recycle it.)<br>When you recycle one or more cards to your Main Deck, buff a friendly unit. (If it doesn't have a buff, it gets a +1 [M] buff. Runes aren't cards.) |
| Kinkou Monk | OGN | 2025-10-28 | When you play me, buff two other friendly units. (Each one that doesn't have a buff gets a +1 [M] buff.) | When you play me, buff up to two other friendly units. (Each one that doesn't have a buff gets a +1 [M] buff.) |
| Nocturne, Horrifying | OGN | 2025-10-28 | [Ganking] (I can move from battlefield to battlefield.)<br>When you look at cards from the top of your deck (and don't draw them) and see me, you may play me for [A]. | [Ganking] (I can move from battlefield to battlefield.)<br>As you look at or reveal me from the top of your deck, you may banish me. If you do, you may play me for [A]. |
| Pack of Wonders | OGN | 2025-10-28 | [E]: Return another friendly gear, unit, or [Hidden] card to its owner's hand. | [E]: Return another friendly gear, unit, or facedown card to its owner's hand. |
| Portal Rescue | OGN | 2025-10-28 | [Action] (Play on your turn or in showdowns.)<br>Banish a friendly unit, then play it to base, ignoring its cost.<br>_(Note: Text only differs for English version of the card)_ | [Action] (Play on your turn or in showdowns.)<br>Banish a friendly unit, then its owner plays it to their base, ignoring its cost. |
| Promising Future | OGN | 2025-10-28 | Each player looks at the top 5 cards of their Main Deck, chooses one, then recycles the rest. Starting with the next player, each player plays those cards, ignoring Energy costs. (They must still pay Power costs.) | Each player looks at the top 5 cards of their Main Deck, banishes one of them, then recycles the rest. Starting with the next player, each player plays those cards, ignoring Energy costs. (They must still pay Power costs.) |
| Ravenborn Tome | OGN | 2025-10-28 | [E]: The next spell you play deals 1 Bonus Damage. (Each instance of damage the spell deals is increased by 1.) | [E]: The next spell you play this turn deals 1 Bonus Damage. (Each instance of damage the spell deals is increased by 1.) |
| Salvage | OGN | 2025-10-28 | [Action] (Play on your turn or in showdowns.)<br>You may kill a gear. Draw 1. | [Action] (Play on your turn or in showdowns.)<br>You may kill up to one gear. Draw 1. |
| Sigil of the Storm | OGN | 2025-10-28 | When you conquer here, recycle one of your runes. | When you conquer here, you must recycle one of your runes. (This doesn’t choose anything.) |
| Sona, Harmonious | OGN | 2025-10-28 | While I'm at a battlefield, ready 4 friendly runes at the end of your turn. | At the end of your turn, if I'm at a battlefield, ready up to 4 friendly runes. |
| Targon's Peak | OGN | 2025-10-28 | When you conquer here, ready 2 runes at the end of this turn. | When you conquer here, ready up to 2 runes at the end of this turn. |
| Teemo, Strategist | OGN | 2025-10-28 | [Hidden] (Hide now for [A] to react with later for [0].)<br>When I defend or I'm played from [Hidden], reveal the top 5 cards of your Main Deck. Deal 1 to an enemy unit here for each card with [Hidden], then recycle them. | [Hidden] (Hide now for [A] to react with later for [0].)<br>When I defend, choose an enemy unit here and reveal the top 5 cards of your Main Deck. Deal 1 to that unit for each card with [Hidden] revealed this way, then recycle the revealed cards. |
| The Boss | OGN | 2025-10-28 | When a buffed unit you control would die, you may pay [C] and exhaust me to spend its buff and recall it exhausted instead. (Send it to base. This isn't a move.)<br>When you conquer, ready me. | If a buffed unit you control would die, you may pay [C], exhaust me, and spend its buff to heal it, exhaust it, and recall it instead. (Send it to base. This isn't a move.)<br>When you conquer, ready me. |
| The Dreaming Tree | OGN | 2025-10-28 | The first time you choose a friendly unit with a spell here each turn, draw 1. | When a player chooses a friendly unit here with a spell for the first time each turn, they draw 1. |
| The Syren | OGN | 2025-10-28 | [1], [E]: Move a friendly unit at a battlefield to your base.<br>_(Note: Text only differs for English version of the card)_ | [1], [E]: Move a friendly unit at a battlefield to its base. |
| Tideturner | OGN | 2025-10-28 | [Hidden] (Hide now for [A] to react with later for [0].)<br>When you play me, you may choose a friendly unit. Move me to its location and it to my original location. | [Hidden] (Hide now for [A] to react with later for [0].)<br>When you play me, you may choose a unit you control at another location. Move me to its location and it to my original location. |
| Unforgiven | OGN | 2025-10-28 | [2], [E]: Move a friendly unit to or from your base.<br>_(Note: Text only differs for English version of the card)_ | [2], [E]: Move a friendly unit to or from its base. |
| Unlicensed Armory | OGN | 2025-10-28 | Discard 1, [E]: Choose a friendly unit. The next time it dies this turn, you may pay [C] to recall it exhausted instead. (Send it to base. This isn't a move.) | Discard 1, [E]: Choose a friendly unit. The next time it would die this turn, you may pay [C] to heal it, exhaust it, and recall it instead. (Send it to base. This isn't a move.) |
| Void Gate | OGN | 2025-10-28 | Spells and abilities affecting units here each deal 1 Bonus Damage. (Each instance of damage the spell deals is increased by 1.) | Spells and abilities deal 1 Bonus Damage to units here. (Each instance of damage the spell deals to a unit here is increased by 1.) |
| Zhonya's Hourglass | OGN | 2025-10-28 | [Hidden] (Hide now for [A] to react with later for [0].)<br>The next time a friendly unit would die, kill this instead. Recall that unit exhausted. (Send it to base. This isn't a move.) | [Hidden] (Hide now for [A] to react with later for [0].)<br>If a friendly unit would die, kill this instead. Heal that unit, exhaust it, and recall it. (Send it to base. This isn't a move.) |
| Falling Star | OGN | 2026-01-14 | Do this twice:<br>Deal 3 to a unit. (You can choose different units.) | Deal 3 to a unit.<br>Deal 3 to a unit. |
| Icathian Rain | OGN | 2026-01-14 | Do this 6 times:<br>Deal 2 to a unit. (You can choose different units.) | Deal 2 to a unit.<br>Deal 2 to a unit.<br>Deal 2 to a unit.<br>Deal 2 to a unit.<br>Deal 2 to a unit.<br>Deal 2 to a unit. |
| Reinforce | OGN | 2026-01-14 | Look at the top 5 cards of your Main Deck. You may play a unit from among them. Its Energy cost is reduced by [5]. Then recycle the remaining cards. | Look at the top 5 cards of your Main Deck. You may banish a unit from among them, then play it, reducing its cost by [5]. Recycle the remaining cards. |
| Arise! | SFD | 2026-01-14 | Play a 2 [M] Sand Soldier unit token for each Equipment you control. Then ready two of them. | Play a 2 [M] Sand Soldier unit token for each Equipment you control. Then do this: Ready up to two of them. |
| Blood Rush | SFD | 2026-01-14 | [Action] (Play on your turn or in showdowns.)<br>[Repeat] [1] (You may pay the additional cost to repeat this spell's effect.)<br>Give a unit [Assault 2]. (+2 [M] while it's an attacker.) | [Action] (Play on your turn or in showdowns.)<br>[Repeat] [1] (You may pay the additional cost to repeat this spell's effect.)<br>Give a unit [Assault 2] this turn. (+2 [M] while it's an attacker.) |
| Deathgrip | SFD | 2026-01-14 | [Reaction] (Play any time, even before spells and abilities resolve.)<br>Kill a friendly unit to give +[M] equal to its Might to another friendly unit this turn. Draw 1. | [Reaction] (Play any time, even before spells and abilities resolve.)<br>Kill a friendly unit. If you do, give +[M] equal to its Might to another friendly unit this turn.<br>Draw 1. |
| Edge of Night | SFD | 2026-01-14 | [Hidden] (Hide now for [A] to react with later for [0].)<br>When you play this from face down, attach it to a unit you control here.<br>[Equip] [C] ([C]: Attach this to a unit you control.) | [Hidden] (Hide now for [A] to react with later for [0].)<br>When you play this from face down, attach it to a unit you control (here).<br>[Equip] [C] ([C]: Attach this to a unit you control.) |
| Janna, Savior | SFD | 2026-01-14 | [Reaction] (Play any time, even before spells and abilities resolve, including to a battlefield you control.)<br>When you play me, heal your units here, then move an enemy unit from here to its base. | [Reaction] (Play any time, even before spells and abilities resolve, including to a battlefield you control.)<br>When you play me, heal your units here, then move up to one enemy unit from here to its base. |
| Jax, Unmatched | SFD | 2026-01-14 | [Deflect] (Opponents must pay [A] to choose me with a spell or ability.)<br>Each Equipment in your hand has [Quick-Draw]. (It gains [Reaction]. When you play it, attach it to a unit you control.) | [Deflect] (Opponents must pay [A] to choose me with a spell or ability.)<br>Your Equipment everywhere have [Quick-Draw]. (Each gains [Reaction]. When you play it, attach it to a unit you control.) |
| Kato the Arm | SFD | 2026-01-14 | [Deflect] (Opponents must pay [A] to choose me with a spell or ability.)<br>When I move to a battlefield, give a friendly unit my keywords and +[M] equal to my Might this turn. | [Deflect] (Opponents must pay [A] to choose me with a spell or ability.)<br>When I move to a battlefield, give another friendly unit my keywords and +[M] equal to my Might this turn. |
| Rek’Sai, Swarm Queen | SFD | 2026-01-14 | When I attack, you may reveal the top 2 cards of your Main Deck. You may play one. Then recycle the rest. If the played card is a unit, you may play it here. | When I attack, you may reveal the top 2 cards of your Main Deck. You may banish one, then play it. If it is a unit, you may play it here. Recycle the rest. |
| Rell, Magnetic | SFD | 2026-01-14 | [Tank] (I must be assigned combat damage first.)<br>When I attack, you may play an Equipment with Energy cost no more than [2], ignoring its cost, and attach it to me. | [Tank] (I must be assigned combat damage first.)<br>When I attack, you may play an Equipment with Energy cost no more than [2], ignoring its cost. If you do, then do this: Attach it to me. |
| Tianna Crownguard | SFD | 2026-01-14 | [Deflect] (Opponents must pay [A] to choose me with a spell or ability.)<br>While I'm at a battlefield, opponents can't score points. | [Deflect] (Opponents must pay [A] to choose me with a spell or ability.)<br>While I'm at a battlefield, opponents can't gain points. |
| Void Burrower | SFD | 2026-01-14 | When you conquer, you may exhaust me to reveal the top 2 cards of your Main Deck. You may play one. Then recycle the rest. | When you conquer, you may exhaust me to reveal the top 2 cards of your Main Deck. You may banish one, then play it. Recycle the rest. |
| Void Rush | SFD | 2026-01-14 | Reveal the top 2 cards of your Main Deck. You may play one of them, reducing its cost by [2]. Draw any you did not play this way. | Reveal the top 2 cards of your Main Deck. You may banish one, then play it, reducing its cost by [2]. Draw any you didn't banish. |
| Yone, Blademaster | SFD | 2026-01-14 | [Weaponmaster] (When you play me, you may [Equip] one of your Equipment to me for [A] less, even if it's already attached.)<br>When I conquer an open battlefield, deal damage equal to my Might to an enemy unit in a base. | [Weaponmaster] (When you play me, you may [Equip] one of your Equipment to me for [A] less, even if it's already attached.)<br>When I conquer a battlefield that was uncontrolled, deal damage equal to my Might to an enemy unit in a base. |
| Guards! | SFD | 2026-04-03 | [Hidden] (Hide now for [A] to react with later for [0].)<br>Play a 2 [M] Sand Soldier unit token. You may pay [C] to ready it. | [Hidden] (Hide now for [A] to react with later for [0].)<br>Play a 2 [M] Sand Soldier unit token. Then do this: You may pay [C] to ready it. |
| Relentless Pursuit | SFD | 2026-04-03 | [Action] (Play on your turn or in showdowns.)<br>Move a friendly unit. You may attach an Equipment with the same controller to it. This turn, that unit has "When I conquer, you may move me to my base." | [Action] (Play on your turn or in showdowns.)<br>Move a friendly unit. You may attach up to one Equipment with the same controller to it. This turn, that unit has "When I conquer, you may move me to my base." |
| Death from Below | UNL | 2026-04-03 | Kill a unit at a battlefield. Then, if it had 3 [M] or less, you may play this from your trash for [A]. | Kill a unit at a battlefield. Then, if it had 3 [M] or less, do this: You may play this from your trash for [A]. |
| Bone Skewer | UNL | 2026-04-03 | [Hidden] (Hide now for [A] to react with later for [0].)<br>Choose a battlefield. An opponent reveals their hand. You may choose a unit from it. They play that unit to that battlefield, ignoring any and all costs. When they do, [Stun] it. (It doesn't deal combat damage this turn.) | [Hidden] (Hide now for [A] to react with later for [0].)<br>Choose a battlefield. An opponent reveals their hand. You may choose a unit from it. They play that unit to that battlefield, ignoring any and all costs. If they do, then do this: [Stun] it. (It doesn't deal combat damage this turn.) |
| Leblanc, Deceiver | UNL | 2026-04-03 | When you conquer or hold, you may discard 1 and exhaust me to play a ready Reflection unit token there. It becomes a copy of another unit there. Give it [Temporary]. | When you conquer or hold, you may discard 1 and exhaust me to play a ready Reflection unit token there. Then do this: It becomes a copy of another unit there. Give it [Temporary]. |
| Mirror Image | UNL | 2026-04-03 | Choose a unit. Play a ready Reflection unit token to your base. It becomes a copy of that unit. Give it [Temporary]. (Kill it at the start of its controller's Beginning Phase, before scoring.) | Choose a unit. Play a ready Reflection unit token to your base. Then do this: It becomes a copy of that unit. Give it [Temporary]. (Kill it at the start of its controller's Beginning Phase, before scoring.) |
| Keeper of Masks | UNL | 2026-04-03 | [Hidden] (Hide now for [A] to react with later for [0].)<br>[Temporary] (Kill me at the start of my controller's Beginning Phase, before scoring.)<br>When you play me, play two Reflection unit tokens here. They become copies of me. | [Hidden] (Hide now for [A] to react with later for [0].)<br>[Temporary] (Kill me at the start of my controller's Beginning Phase, before scoring.)<br>When you play me, play two Reflection unit tokens here. Then do this: They become copies of me. |
| Rengar, Trophy Hunter | UNL | 2026-04-03 | [Ambush] (You may play me as a [Reaction] to a battlefield where you have units.)<br>I can be played to a battlefield where there are enemy units (even if you don't have units there). | [Ambush] (You may play me as a [Reaction] to a battlefield where you have units.)<br>I can [Ambush] to a battlefield where there are enemy units, even if you don't have units there. |
| Draven, Vanquisher | SFD | 2026-07-23 | When I win a combat, play a Gold gear token exhausted.<br>When I attack or defend, you may pay [C]. If you do, give me +2 [M] this turn. | When I win a combat, play a Gold gear token exhausted.<br>When I attack or defend, you may pay [C] to give me +2 [M] this turn. |
| Emperor’s Dais | SFD | 2026-07-23 | When you conquer here, you may pay [1] and return a unit you control here to its owner's hand. If you do, play a 2 [M] Sand Soldier unit token here. | When you conquer here, you may pay [1] and return a unit you control here to its owner's hand to play a 2 [M] Sand Soldier unit token here. |
| Fizz, Trickster | SFD | 2026-07-23 | When you play me, you may play a spell from your trash with Energy cost no more than [3], ignoring its Energy cost. Recycle that spell after you play it. (You must still pay its Power cost.) | When you play me, you may play a spell from your trash with Energy cost no more than [3], ignoring its Energy cost. Then recycle it. (You must still pay its Power cost.) |
| Diana, Lunari | UNL | 2026-07-23 | When a showdown begins here, you may pay [1]. If you do, [Predict], then reveal the top card of your Main Deck. If it's a spell, draw it. (To Predict, look at the top card of your Main Deck. You may recycle it.) | When a showdown begins here, you may pay [1] to [Predict], then reveal the top card of your Main Deck. If it's a spell, draw it. (To Predict, look at the top card of your Main Deck. You may recycle it.) |
| Stalking Wolf | UNL | 2026-07-23 | [Ambush] (You may play me as a [Reaction] to a battlefield where you have units.)<br>As an additional cost to play me, kill a Bird, Cat, Dog, or Poro you control. You may play me to its battlefield (even if you don't have other units there). | [Ambush] (You may play me as a [Reaction] to a battlefield where you have units.)<br>As an additional cost to play me, kill a Bird, Cat, Dog, or Poro you control. You may [Ambush] me to its battlefield, even if you don't have other units there. |
| Astral Heron | VEN | 2026-07-23 | When you play your first card each turn, if I'm at a battlefield, your next card costs [2][A][A] less. | When you play your first card each turn, if I'm at a battlefield, the next card you play this turn costs [2][A][A] less. |
| Gangplank, Naval | VEN | 2026-07-23 | [Empower] [C][C] ([C][C]: Empower me. Use only if not Empowered.)<br>[Empowered][>] If a spell or ability that chooses me would stun me, give me -[M], or return me to hand, give me +3 [M] instead. | [Empower] [C][C] ([C][C]: Empower me. Use only if not Empowered.)<br>[Empowered][>] If a spell or ability that chooses me would stun me, give me -[M], or return me to hand, give me +3 [M] this turn instead. |
| Resonating Strike | VEN | 2026-07-23 | [Hidden] (Hide now for [A] to react with later for [0].)<br>[Reaction] (Play on your turn or in showdowns.)<br>Choose a battlefield you control and a unit you control at a different location. Move that unit to that battlefield and give it +2 [S] this turn. | [Hidden] (Hide now for [A] to react with later for [0].)<br>[Reaction] (Play any time, even before spells and abilities resolve.)<br>Choose a battlefield you control and a unit you control at a different location. Move that unit to that battlefield and give it +2 [S] this turn. |
| Elnuk Herd | RAD | 2026-10-09 | [Hidden] (Hide now for [A] to react with later for [0].)<br>When you play me, give another friendly unit +3 [M] this turn, then recycle me if I was played from face down. | [Hidden] (Hide now for [A] to react with later for [0].)<br>When you play me, give a friendly unit +3 [M] this turn, then recycle me if I was played from face down. |
| Last Caress | RAD | 2026-10-09 | [Reaction] (Play any time, even before spells and abilities resolve.)<br>The next unit you play this turn (even from face down) can be played to any battlefield. When you play it, [Buff] it. (Give it a +1 [M] buff if it doesn't have one.) | [Reaction] (Play any time, even before spells and abilities resolve.)<br>The next unit you play this turn, even from face down, can be played to any battlefield. When you play it, [Buff] it. (Give it a +1 [M] buff if it doesn't have one.) |
| Forbidden Technique | RAD | 2026-10-09 | Ready a unit.<br>When you play a card with Energy cost [7] or more, you may play this from your trash for [1][C][C]. Banish this. | Ready a unit.<br>When you play a card with Energy cost [7] or more, you may play this from your trash for [1][C][C]. Then banish this. |
| Neeko, Blending In | RAD | 2026-10-09 | (Neutral cards can go in decks of any Domain.)<br>If Neeko is in your deck, choose 3 different legends in addition to your starting legend. (Different means none match names.)<br>When you play me, choose one of those Legends and add it to your Legend Zone while I'm on the board. | (Neutral cards can go in decks of any Domain.)<br>If Neeko is in your deck, choose up to 3 different legends in addition to your starting legend. (Different means none match names.)<br>When you play me, choose one of those Legends and add it to your Legend Zone while I'm on the board. |

---

## 6. FAQs, rulings, and judge resources

- **Official rulings exist only as articles.** Riot publishes one rules FAQ per set: Origins (2025-10-16, retired), Spiritforged (2026-01-14), Unleashed (2026-04-29), Vendetta (2026-08-14), Radiance (2026-10-26). Since Radiance, it also adds "Unique Interactions" Q&A inside the patch notes, explicitly "a collection of official rulings". FAQ answers take precedence over the current CR until the next CR is released, and each new CR absorbs the previous FAQ (stated in the Vendetta and Radiance patch notes).
- FAQs can change rules (Deflect per choice, Spiritforged FAQ), preview errata, and reverse earlier FAQ statements (the Attack/Defend trigger count in the first patch notes).
- **No public rulings database.** Riot has no searchable, card-indexed rulings or judge-ruling database. "Watcher", the official card-wording database referenced by the TR (204.5.a, 420.2), has not been published; judges supply Watcher wordings on request. Community sites (riftbound.gg, riftwatch.gg, riftwatcher.com, riftboundfaq.com, runeweave.com, a Hugging Face dataset) aggregate errata and rulings unofficially.
- **Judges**: certification is through UVS Games' judge test (linked from the hub: https://locator.riftbound.uvsgames.com/). Riot does not publish individual judge rulings. Judges may explain rules and card text and give Watcher wordings, but may not give strategic or game-specific predictions (TR 204.5.a, March 2026 changelog). The head judge's ruling is final (413.4).
- Community feedback goes into updates. Riot credits judge feedback (for example, a community judge, also the author of the rules archive) in the TR changelogs.
