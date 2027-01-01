# Card rulings: what each card does, as Riot ruled it

Rulings and rules that decide how one card plays, found while implementing it. Every entry
names its source (a FAQ, patch note or Core Rules section; the links are in
[RULES.md](RULES.md)) and how the engine follows it. Add to it whenever a FAQ, patch note or
rule settles a card.

Card text and quotes from the rules are (c) Riot Games ([README](../README.md#notices)).

## Ahri, Confident (Radiance, unit)

"[Disarm] When you reduce the Might of an enemy unit here by 1 or more, give me +1 Might this
turn."

- No FAQ or patch note rules on it (searched 2026-12-18).
- Engine reading (2026-12-18): a "-Might this turn" from a spell or ability of
  her controller's (her own [Disarm] included) that takes 1 or more from an enemy unit at her
  battlefield triggers it; one that takes nothing (a unit already at "a minimum of 1") does
  not. Auras that give -Might, and a base Might set lower, do not count. Scenario
  `chosen-groups/confident-grows-on-disarm`.

## Ahri, Nine-Tailed Fox (Origins, legend)

"When an enemy unit attacks a battlefield you control, give it -1 Might this turn, to a
minimum of 1 Might."

- No FAQ or patch note rules on it (searched 2026-12-18).
- Engine reading: each enemy unit that becomes an attacker at a battlefield you control as the
  combat opens (or joins it later) triggers it once; the battlefield is still yours then.
  Scenarios `chosen-groups/legend-*`.

## Astral Heron (Vendetta, unit)

"When you play your first card each turn, if I'm at a battlefield, your next card costs
{2}[Rainbow][Rainbow] less."

- Vendetta FAQ (rules 727.1, 727.1.b): the reduction goes to the card put on the chain after
  the trigger has resolved; the errata reads "your next card this turn". Core rule 420.5
  names the Heron: "played" is the Play action.
- Played to a battlefield as the first card of the turn, it sees its own play and discounts
  the second card, never itself (riftjudge ruling 12122 and riftboundfaq, unofficial, read
  2026-12-23). Played to the base, or after another card, nothing.
- Engine: a permanent sees its own play (rules key `trigger.you-play`), the count of cards
  played is 1 as its trigger is checked, and the trigger goes on the chain: the discount
  waits until it resolves. Scenario `first-card/played-first-to-a-battlefield`. The
  client shows the changed cost on the hand's cards.
- "This turn" (the errata): a reduction no second card took is gone when the turn ends, on
  the opponent's turn too (a first card played from facedown there gives nothing to the
  next turn).
  Scenario `first-card/unused-discount-lapses`.

## Curtain Call (Unleashed, spell)

"[Repeat] — {1} / [Rainbow] / {1}[Rainbow]. Choose one you haven't already chosen — • Draw 1.
• Deal 2 to a unit at a battlefield. • Deal 3 to a unit at a base. • Give a unit at a
battlefield -4 Might this turn."

- No FAQ or patch note rules on it (searched 2026-12-17).
- Engine reading (2026-12-18): each of the three Repeat costs is paid on its own
  (each one more repeat, up to four modes in all), and every repeat takes a mode the spell has
  not taken, with its own target. Scenarios `repeat-modes-and-fourth-spell/final-bow-*`.

## Darius, Executioner (Origins, unit)

"Other friendly units have +1 Might here."

- No FAQ or patch note says whether a bare "here" on a unit covers its base (searched
  2026-12-18). The Core Rules (2026-10-09) point to yes: a unit's Location is the Base or
  Battlefield it occupies (rule 146.1), "here" is information read from the source as the
  instruction is carried out (rule 359.3.f, with Yasuo, Remorseful moved back to base as the
  example), and rule 464.2.b reassigns "here" to a base. Rule 053.3 ("Battlefields say
  here") is about a battlefield's own text.
- Searched again online (2026-12-18: the rules sites, RiftJudge, the League wiki's ruling
  history for Darius and Garen, Commander): no question or ruling about these auras in a
  base. The wiki lists no ruling for either card.
- Engine reading (2026-12-18): for auras, counts and conditions, "here"
  on a permanent in a base is that base (`target.here-base`): Darius, Garen, Commander and
  Trusty Ramhound work there. "At my battlefield" needs a battlefield. Scenario
  `rulings/here-is-a-base-too`.

## Darius, Trifarian (Origins, unit)

"When you play your second card in a turn, give me +2 Might this turn and ready me."

- Rules FAQ: played as your second card of the turn, he readies and gains 2 Might ("Triggers
  like this are evaluated immediately after the event that takes place, at which point Darius
  is on the board"). Played as the third card he does not, and a card played after him does
  not count either: he must be on the board right after the second card.
- Engine reading (2026-12-18): a card watches its own play for "your Nth card in a
  turn" triggers (`trigger.you-play`). Scenario `audit-fixes/second-card-sees-itself`.
  The same holds for every "When you play a card" watcher: see Zero Point Inflection below.

## Deathgrip (Spiritforged, spell)

"Kill a friendly unit. If you do, give +Might equal to its Might to another friendly unit this
turn. Draw 1." (errata)

- Errata: the kill is no longer a cost. If the unit does not die (its death is replaced), no
  Might is given; the card is still drawn.
- Engine reading (2026-12-18): the Might is the unit's Might on the board as it was
  killed, "this turn" bonuses included. As the spell resolves, an optional replacement of that
  death is taken without asking. Scenarios `audit-fixes/dying-grasp-*`.

## Dragon Roost (Vendetta, battlefield)

"Any player may pay [Rainbow][Rainbow] as an additional cost to play a Dragon. If they do,
they play it to this battlefield."

- No FAQ or patch note rules on it (searched 2026-12-18).
- Engine reading (2026-12-18): a Dragon unit played at its normal speed may go to
  the Roost, whoever controls it, paying [Rainbow][Rainbow] more; played elsewhere it costs
  nothing more. Ambush or hidden plays are not offered the Roost. Scenarios
  `storms-and-dragons/roost-*`.

## Dockside Lock-Up (Radiance, gear)

"[Deploy] When you play this, banish a unit here. When you hold here, kill this to play the
banished card, ignoring its cost. (Tokens aren't cards.)"

- No FAQ or patch note rules on it (searched 2026-12-18).
- Engine reading (2026-12-18): the unit banished is marked as kept by the gear;
  on a hold the gear is killed and its controller plays that card from its owner's
  banishment, ignoring its cost (a unit asks where to go). A banished token ceased to exist,
  so nothing is played. Scenario `pets-and-brush/lockup-plays-the-banished-unit-on-a-hold`.

## Ezreal, Prodigal Explorer (Spiritforged, legend)

"Exhaust: [Reaction] — Draw 1. Use only if you've chosen enemy units and/or gear twice this
turn with spells or unit abilities."

- No FAQ or patch note rules on it (searched 2026-12-13).
- Engine reading: each spell or unit ability of the player's that chooses one or more enemy
  units or gear counts once, however many enemies it chose (a spell choosing two enemy units is
  one time). Choosing happens as a spell is played, an ability activated or a trigger put on the
  chain. Gear abilities, legend abilities and battlefield abilities do not count; a unit gear's
  ability does (it is a unit).

## Fallen Feline (Vendetta, unit)

"When you play me, name a spell. While I'm at a battlefield, opponents can't play spells
with that name."

- No FAQ or patch note rules on it (searched 2026-12-18).
- Engine reading (2026-12-18): the spell is named as Fallen Feline is played (a
  play step, like "As you play this, name a tag"), among the names of the spells of the
  loaded cards, not as its trigger resolves. Opponents cannot start playing a spell of that
  name while it is at a battlefield (an effect that plays one is not stopped yet). Scenarios
  `pets-and-brush/feline-*`.

## Fox-Fire (Origins, spell)

"[Hidden] [Action] Kill any number of units at a battlefield with total Might 4 or less."

- No FAQ or patch note rules on it (searched 2026-12-18).
- Engine reading (2026-12-18): the units are chosen one at a time as it is played,
  all at the first one's battlefield, friendly or enemy, each only while the Might of all
  chosen stays 4 or less (their Might as they are chosen); none may be chosen. Scenarios
  `chosen-groups/fox-flame-*`.

## Here to Help (Spiritforged, spell)

"You may play a unit from hand to a battlefield you control, reducing its cost by {3}."

- Engine reading (2026-12-18): the unit is chosen as the spell is played (an
  optional target); as it resolves it is played to a battlefield its player controls, its
  Energy cost {3} less, Power still paid. Scenario `storms-and-dragons/glad-to-help-*`.

## Ivern, Green Father (Unleashed, legend) and the Brush token

"When you conquer or hold, you may exhaust me to replace that battlefield with a Brush
battlefield token." Brush: "Bird, Cat, Dog, Poro, and Ivern units here have +1 Might. When
you score here, you may replace this with the battlefield it replaced."

- No FAQ or patch note rules on it (searched 2026-12-18). Rule 439 (replace): the token
  inherits the effects on the battlefield, the battlefield goes to banishment, a replaced token
  ceases to exist. Community answers (RiftJudge questions 9490, 9987, 9988) agree: the swap
  back is optional and only at the Brush that was scored.
- Engine reading (2026-12-18): the place keeps its controller, units, facedown
  card and this turn's scores; the effects given to the battlefield object (keywords, grants)
  move to the new one. Ivern on a Brush replaces it with a new Brush, and the original
  battlefield is then gone (the old token ceased to exist, so nothing can swap it back).
  Scenarios `pets-and-brush/fennick-replaces-*`, `brush-swaps-back-on-the-next-hold`.

## Ivern, Nurturer (Unleashed, unit)

"… Then if you revealed a Bird, Cat, Dog, or Poro, do this: [Buff] a friendly unit."

- "Do this:" makes a new ability as the first resolves (rules 388-389): once one of the four
  tags was revealed, the buff goes on the chain and its friendly unit is chosen then. Scenarios
  `pets-and-brush/nurturer-*`.

## Jhin, Meticulous Killer (Unleashed, unit)

"If you've spent {4} or more to play a spell this turn, you may play me for [Mind]."

Source: the Unleashed FAQ ("If I play Singularity and my opponent counters
it, can I still play Jhin, Meticulous Killer for [C] this turn?").

- The Energy counts once the spell is a finalized chain item: a spell countered later still
  counts (the Energy was not unspent). A play undone during its own process of play does not.
- Engine: the Energy paid to play a spell is kept on it (`GameObject.spent`) and the turn's
  highest per player (`TurnFlags.spell_spent`), both set as it is paid; a counter changes
  neither. The same reading serves Prepared Neophyte, Revna the Lorekeeper and Forgotten
  Library ("if you spent {4} or more" reads the spell the trigger saw).

## Jhin, Virtuoso (Unleashed, legend)

"When you play a spell, if you spent {4} or more, you may banish it. Then, if there are four
spells banished with me, put each in its trash, channel 4 runes, and draw 1."

- No FAQ or patch note says whether "banish it" removes the spell from the chain before it
  resolves (searched 2026-12-15). No official ruling.
- Community readings, not official: [Riftjudge question
  10730](https://app.riftjudge.com/questions/10730) (a spell countered before Jhin's ability
  resolves is no longer on the chain and cannot be banished) and the [Hextech Analytics Jhin
  page](https://hextechanalytics.com/legends/jhin) (the spell still resolves; it goes to
  banishment instead of the trash). Riftjudge read 2026-12-18; the Hextech page refused
  automated requests that day (HTTP 429), so its reading is as reported, not re-read.
- The Core Rules settle the timing: a spell is played once it has resolved (rules 350.1,
  420.4.a), and a countered spell was not played (426.1.b). Jhin's ability triggers after the
  spell has resolved and banishes it from its owner's trash; a countered spell does not
  trigger it. A spell that put itself somewhere as it resolved (Time Warp banishes itself)
  stays there and is not banished with Jhin. "Then, if there are four spells banished with me"
  is checked as a spell is banished with Jhin, so the fourth spell pays off at once: the four go to
  their owners' trashes, then Jhin's controller channels 4 runes and draws 1
  (`{ do: banish_with_me, at: 4, effect: … }`). Scenarios `repeat-modes-and-fourth-spell/silvan-*`.

## Kai'Sa, Evolutionary (Origins, unit)

"When I conquer, you may play a spell from your trash with Energy cost less than your points
without paying its Energy cost. Then recycle it. (You must still pay its Power cost.)"

- No FAQ or patch note rules on it (searched 2026-12-18).
- Engine reading (2026-12-18): the points are counted as the trigger goes on the
  chain, after the conquest's point; "less than" is strict (3 points: a spell costing {2} or
  less). "Then recycle it" is read as the spell going to the bottom of the Main Deck instead
  of the trash as it resolves (as "Recycle that spell after you play it"). Scenario
  `chosen-groups/evolutionary-plays-a-cheap-spell-from-the-trash`.

## Keeper's Verdict (Unleashed, spell)

"Choose an enemy unit at a battlefield. Its owner places it on the top or bottom of their Main
Deck."

- No FAQ or patch note rules on it (searched 2026-12-17).
- Engine reading: the owner (not the caster) chooses, as it resolves; the unit goes on top
  first and its owner then keeps it there or recycles it (`put … to: deck_top_or_bottom`,
  answered as a Predict question). The card is public on its way there.

## Minotaur Reckoner (Spiritforged, unit)

"Units can't move to base."

- Engine reading (2026-12-18): no Standard Move to base, and no effect moves a
  unit to base, for both players; a recall ("return to base" that is not a move) still works.
  Scenario `storms-and-dragons/minotaur-blocks-moves-to-base`.

## Orianna, Lady of Clockwork (Radiance, legend)

"At the start of your Main Phase, you may pay {1} to choose a friendly gear. It becomes a unit
gear with Might equal to its Energy cost until you choose another gear with me."

Source: the Radiance patch notes (three Orianna questions and the note on
attached units); rules 178 (more than one type), 143.5, 435.1.h, 718.6.

- An object with two types has the properties of both (rule 178): a unit gear has Might, takes
  damage, has the standard move and is hit by "kill all units" and "kill all gear" alike.
- An attached Equipment chosen detaches as it becomes a unit: units cannot be attached. Its
  Equip ability can still be activated and Weaponmaster can choose it, but nothing happens on
  resolve.
- A gear with Deploy at a battlefield becomes a unit gear on resolve; if its controller does not
  control that battlefield, it becomes contested and a combat or showdown is staged in the next
  cleanup. (Engine: the cleanup contests a battlefield where a player has units and no control;
  checked with The Ball in `meta/ball-moved-as-a-unit-deals-2`.)
- Choosing another gear: the previous one stops being a unit as the trigger is finalized (put on
  the chain), the new one becomes a unit as it resolves; in between neither is a unit. Equipment
  attached to the previous one stays attached (its Might bonus stops applying, its text still
  applies); a Deploy gear in base stays in base.
- Engine: `{ do: unit_gear }` keeps the source on the gear (`unit_by`); declining the trigger in
  a later turn leaves the gear a unit.

## Portal Rescue (Origins, spell)

"Banish a friendly unit, then its owner plays it to their base, ignoring its cost." (errata)

- The owner plays it, to the owner's base: a unit taken from an opponent goes back to
  that opponent's side. The same
  for Temporal Breach and Chronobreak. The block is
  `its_controller` with `owner: true`.

## Promising Future (Origins, spell)

"Each player looks at the top 5 cards of their Main Deck, banishes one, then recycles the
rest. Then each player plays the card they banished, ignoring its Energy cost." (errata)

- Errata, shared with Rek'Sai, Void Burrower and Void Rush: the card is banished first, then
  played from banishment. A card that cannot be played stays banished.
- Engine reading (2026-12-18): `take: play` and `take: keep` banish the card (events
  `revealed`, `put`), and each player plays only the card they own among the chosen ones.
  Scenarios `chosen-then-played/*`, `hidden-plays/deck-play-hidden-from-opponent`.

## Renata Glasc, Industrialist (Spiritforged, unit)

"Your tokens enter ready."

- No official ruling found against "play a Gold gear token exhausted" (searched 2026-12-18).
  Community sources agree that Renata wins: her text replaces how the token enters (rule
  369.3, like "I enter ready"), and guides count on Gold being usable the turn it is made.
- Searched again online (2026-12-18): still nothing official. RiftJudge question 10698
  (Reflection tokens) reads her text as covering every token you make and says it matters
  for effects that do not say "ready"; it does not treat "exhausted". Rule 184.1 lets the
  effect that makes a token say ready or exhausted (Treasure Hunter's Gold is the rulebook's
  example), and "enter ready" is a replacement of how a permanent enters (rule 369.3).
- Engine reading (2026-12-18): every token, gear too, and one "played
  exhausted" enters ready. Scenario `rulings/tokens-enter-ready-beats-exhausted`.

## Sett, The Boss (Origins, legend)

"… heal it, exhaust it, and recall it." (errata; Highlander has the same words)

- Engine reading (2026-12-18): the saved unit's damage is removed before it is
  exhausted and recalled (event `healed`). Scenarios `boss/*`.

## Sona, Harmonious (Origins, unit)

Printed: "While I'm at a battlefield, ready 4 friendly runes at the end of your turn." Errata
(the Origins card errata): "At the end of your turn, if I'm at a
battlefield, ready up to 4 friendly runes."

- The Unleashed FAQ (the trigger sequence) splits it into
  the condition "At the end of your turn, if I'm at a battlefield," and the effect "ready up to
  4 runes": the condition is checked as it triggers, not when it resolves.
- Engine: an end-of-turn trigger with the condition "I'm at a battlefield", readying up to 4
  of its controller's exhausted runes (fewer if fewer are exhausted). The card list still has
  the printed text; the recognizer reads it as the errata.

## Seraphic Wyvern (Radiance, unit)

"If you would channel runes, channel that many runes plus 1 exhausted rune instead."

- Engine reading (2026-12-18): every channel of its controller's (the Channel Phase
  and effects) channels one more rune, exhausted, per Wyvern; nothing when the channel would
  be of no rune. Scenario `storms-and-dragons/wyvern-channels-one-more`.

## The Ball (Radiance, gear)

"[Deploy] [Ganking] When you play or move this, choose one — • Draw 1. • Deal 2 to enemy units
here."

- No FAQ entry of its own (Radiance patch notes, 2026-12-13). [Ganking] only matters while it
  is a unit gear (Orianna, Lady of Clockwork); a gear moved by an effect ("Command: Attack")
  also counts as moving it, so the trigger fires.

## Runeblade Anvil (Radiance, gear)

"When you play this or when this leaves the board, banish the top card of your Main Deck.
Until your next Ending Phase, you may play that card. (You still pay its costs.)"

- The permission lasts until the **start** of its controller's next Ending Phase, then it is
  lost. Killed during your own turn (before your Ending Phase): it ends as this turn's Ending
  Phase begins, so the card cannot be played in that Ending Phase. Killed during an opponent's
  turn, or during your own Ending Phase: it lasts until your next turn's Ending Phase begins.
  Source: the Radiance FAQ (three questions on Runeblade Anvil).
- Engine: the banished card gets a play permission for its player; permissions made before an
  Ending Phase of that player begins are dropped as it begins (one made during that Ending
  Phase survives). The card is played with its normal costs and timing.

## The List (Unleashed, gear)

"As you play this, name a tag. (For example, Miss Fortune, Demacia, and Poro are tags.)
Exhaust: Give a unit with the named tag -2 Might this turn."

- Naming a tag (rules 759-763, added with Vendetta: the patch notes,
  "Naming Cards, Types, and Tags"): a player cannot name a tag that does not exist on Riftbound
  cards or tokens; rule 763.1 lists every tag. Naming a card (762) must name a card legal in the
  format, never a token.
- Engine: the tag is named as a play step, from the tags on the loaded cards (the card pack is
  every Riftbound card, so this is the list of rule 763.1). The tag stays on the gear while it
  is on the board.

## Vaults of Helia (Unleashed, battlefield)

"When you hold here, your non-token units cost {1} more to play this turn."

- No FAQ or patch note rules on it (searched 2026-12-18).
- Engine reading (2026-12-18): the battlefield keeps the change this turn and it
  applies to whoever controls it; should another player take it the same turn, the change
  would follow the new controller (rare: the hold is at the start of the holder's turn).
  Scenario `pets-and-brush/vaults-raise-unit-costs-after-a-hold`.

## Vi, Peacekeeper (Unleashed, unit)

"[Ambush] When I attack, [Stun] an enemy unit here."

- Core Rules (2026-10-09, combat designations, rule 383): a unit that comes to the
  battlefield of an ongoing combat becomes an attacker or defender, by its controller's side,
  in the cleanup after it arrives; its "When I attack" / "When I defend" triggers then, checked
  once per combat. Community rulings agree: played with Ambush by the attacking player, Vi
  stuns (RiftJudge question 10034); played by the defending player, she joins as a defender
  and does not (question 10724).
- Engine reading (2026-12-18): `combat.join`. Scenarios
  `joining-a-combat/*`.

## Volibear, Relentless Storm (Origins, legend)

"When you play a [Mighty] unit, you may exhaust me to channel 1 rune exhausted."

- Engine reading (2026-12-18): the unit is [Mighty] (5 Might or more) as it enters,
  with what auras give it then. Scenario `storms-and-dragons/storm-channels-on-a-mighty-play`.

## Yone, Blademaster (Spiritforged, unit)

"When I conquer a battlefield that was uncontrolled, …" (errata, printed "an open battlefield")

- Engine reading (2026-12-18): `conquer_open` looks at who controlled the battlefield
  before the conquest, in combat too. No scenario: a lone unit arriving at an uncontrolled
  battlefield with no enemy takes it without a combat, the case already covered
  (`mighty-and-equipment/conquer-open-hits-a-base`).

## Zero Point Inflection (Radiance, gear)

"When you play a card, draw 2."

- Community ruling (RiftJudge question 13081, 2026-10-26, a suggested answer marked
  verified, not from Riot): yes, it triggers on its own play. Play triggers are checked once
  the play is complete, and the gear is on the board with its ability by then (the answer
  cites rule 420.4.a; the number was not checked against the rules text). RiftArcane's card
  page says the same. It agrees with the official FAQ answer for Darius, Trifarian.
- Engine reading (2026-12-18): every permanent's "When you play …"
  sees its own play when it passes the filter; "another" (play filter `other`) leaves it out
  (Cithria of Cloudfield, Reluctant Leader, Gentle Gemdragon's "me or another Dragon").
- "When you draw 1 or more cards with 9 or more other cards in your hand": no ruling found
  (2026-12-28). Engine reading: cards are drawn one at a time (414.1), so the second card of a
  "draw 2" counts the first one among the others: it goes off from 8 cards in hand. If both
  are one event, it needs 9.
  Scenario `rulings/a-permanent-sees-its-own-play`.

## Illaoi, Prophet of the Great Kraken (Vendetta, unit)

"When you play me or when I score, play a {1} Might Tentacle unit token from Bilgewater."

- No ruling found (2026-12-19). Engine reading: "when I score" triggers when its controller
  scores a point by conquering or holding the battlefield where the unit is; a point that is
  replaced or forbidden does not trigger. Scenario `repeats-and-control/a-token-when-i-score`.
- The text names no place: its controller chooses their base or a battlefield they control for
  the Tentacle (185.2.a, 355.2). Scenario `repeats-and-control/a-token-where-i-scored`.

## Possession (Origins, spell) and Glowstone (Vendetta, gear)

"Take control of it and recall it."

- No ruling found (2026-12-19) on the Equipment attached to a unit whose control changes.
  Engine reading: the Equipment stays with its controller, detached; the unit goes to the new
  controller's base as it is (ready or exhausted, damage kept).
  Scenario `repeats-and-control/take-control-and-recall`.

## King's Edict (Origins, spell)

"Starting with the next player, each other player chooses a unit you don't control that
hasn't been chosen for this spell. Kill those units."

- No ruling found (2026-12-19). Engine reading (two players): the opponent chooses one of
  their own units, the only units the caster does not control, as the spell resolves, and it
  is killed. With more players a unit of another opponent could be chosen: not modeled.

## Teemo, Strategist (Origins, unit)

"When I defend, choose an enemy unit here and reveal the top 5 cards of your Main Deck. Deal
1 to that unit for each card with [Hidden] revealed this way, then recycle the revealed
cards." (errata)

- Errata: the printed "or I'm played from [Hidden]" is gone. Engine reading (2026-12-26): one
  trigger, on defending; the unit is chosen as the trigger goes on the chain, before the
  cards are revealed. The printed wording is still a block the test pack plays: scenario
  `picks-and-reveals/played-from-hidden-it-reveals-too`.

## Card Sharp (Spiritforged, unit)

"When you play me, you and each opponent may play a Gold gear token exhausted. For each
opponent who did, you play a Gold gear token exhausted."

- No ruling found (2026-12-19). Engine reading: the controller always takes their own Gold
  (nothing is lost by it); each opponent is asked as the trigger resolves.
  Scenario `picks-and-reveals/gold-for-each-who-took-it`.

## Wild Claw (Vendetta, spell)

"… Then you may do this: Empower it."

- No ruling found (2026-12-19). The "may" is asked once the card played from the
  dig has entered; nothing happens if no card was played.
  Scenario `picks-and-reveals/dug-played-and-empowered`.

## Bullet Time (Origins, spell), Hextech Anomaly and Ancient Henge (Spiritforged, gear)

"Pay any amount of [Rainbow] to deal that much damage to all enemy units at a battlefield."

- No ruling found (2026-12-19). Engine reading: the amount is chosen and paid as the effect
  resolves (0 is allowed), not as the card is played; abilities that pay any amount to [Add]
  resolve at once, as other abilities that add resources do.
  Scenario `picks-and-reveals/pay-any-amount-to-deal-that-much`.

## Solari Shrine (Origins, gear), Immortal Phoenix (Origins, unit)

"When you kill a stunned enemy unit, you may exhaust this to draw 1."

- No ruling found (2026-12-19). Engine reading: a kill belongs to the player whose spell or
  ability is resolving as the unit dies; a unit killed by combat damage is killed by the other
  side of that combat (not "with a spell").
  Scenarios `kills-and-costs/a-stunned-enemy-killed-in-combat`,
  `kills-and-costs/a-combat-kill-leaves-me-in-the-trash`.

## Teemo, Swift Scout (Origins, legend)

"You may pay {1} to hide a card with [Hidden] instead of [Rainbow]."

- No ruling found (2026-12-19). Engine reading: the choice is not asked; hiding costs {1}
  whenever the Energy can be paid, else [Rainbow].
  Scenario `kills-and-costs/hiding-for-one-energy`.

## Zilean, Time Mage (Unleashed, unit)

"… you may play that token and an additional copy of it instead."

- No ruling found (2026-12-19). Engine reading: the copy is always taken (the "may" is not
  asked), for the first token unit played each turn.
  Scenario `kills-and-costs/a-token-and-its-copy`.

## Kraken Hunter (Origins, unit)

"As you play me, you may spend any number of buffs as an additional cost."

- No ruling found (2026-12-19). Engine reading: one buff from each unit chosen (a unit is
  chosen once, also one with several buffs).
  Scenario `kills-and-costs/buffs-spent-pay-my-power`.

## Unlicensed Armory (Origins, gear)

"The next time it would die this turn, you may pay [Fury] to heal it, exhaust it, and recall it
instead." (errata)

- The errata settles that the unit is healed. No ruling found on the rest (2026-12-19). Engine
  reading: the question is asked only while [Fury] can
  be paid. Scenario `control-and-shields/paid-it-is-recalled-instead`.

## Hostile Takeover (Spiritforged, spell)

"Take control of an enemy unit at a battlefield. Ready it. (Start a combat if other enemies are there. Otherwise, conquer.)"

- No ruling found (2026-12-19). Engine reading: the unit stays at its battlefield, its
  Equipment detached and left to its controller; at end of turn it goes to its owner's base
  only if its owner does not control it then.
  Scenarios `control-and-shields/a-combat-with-the-other-enemies`,
  `control-and-shields/given-back-at-end-of-turn`.

## Profiteer (Vendetta, unit)

"When you play me, you may disempower something you control to empower a legend, unit, or gear."

- No ruling found (2026-12-19). Engine reading: the object empowered is another one than
  the one disempowered, of any player.
  Scenario `control-and-shields/empower-moved-to-a-legend`.

## Gangplank, Naval (Vendetta, unit)

"If a spell or ability that chooses me would stun me, give me -Might, or return me to hand, give me +3 Might instead."

- No ruling found (2026-12-19). Engine reading: only for a target the spell or ability
  chose (not "all units", not its own source); the +3 Might lasts this turn.
  Scenario `control-and-shields/a-stun-gives-might-instead`.

## Hexplosive Minefield (Radiance, spell)

"Kill any number of friendly Bomb tokens. At end of turn, play that many Bomb tokens to a single battlefield."

- No ruling found (2026-12-19). Engine reading: up to 6 Bombs are chosen as it is played;
  only those the spell killed are counted (not the Bombs their own deaths kill); the
  battlefield is chosen at end of turn. With no Bomb killed, nothing waits for the end of turn
  and no battlefield is asked (settled 2026-12-28: zero tokens go nowhere).
  Scenarios `control-and-shields/one-bomb-killed-one-played`,
  `control-and-shields/none-killed-none-played`.

## The Zero Drive (Spiritforged, gear)

"{3}[Mind], Banish this: Play all units banished with this, ignoring their costs. (Use only if unattached.)"

- No ruling found (2026-12-19). Engine reading: a unit is "banished with this" when the
  Deathknell this Equipment gave it banished it while the Equipment was still on the board;
  units of any owner are played, each by the ability's controller.
  Scenarios `last-cards/units-banished-with-it-are-played`, `last-cards/not-while-attached`.

## Void Hatchling (Spiritforged, unit)

"If you would reveal cards from a deck, look at the top card first. You may recycle it. Then reveal those cards."

- No ruling found (2026-12-19). Engine reading: for the reveals its controller
  makes (of any deck), once per reveal instruction. The card looked at is the top one of the deck
  to be revealed: an opponent's for Drakehound Packmaster. Blind Fury has each opponent reveal
  theirs: the caster's Hatchling does not look, the opponent's does. Scenarios
  `seen-in-play/the-look-is-at-the-deck-revealed`, `seen-in-play/the-look-is-of-who-reveals`.
  Scenarios `last-cards/the-top-card-recycled-before-the-reveal`, `last-cards/no-look-without-it`.

## Bone Skewer (Unleashed, spell)

"An opponent reveals their hand. You may choose a unit from it. They play that unit to that battlefield, ignoring any and all costs. When they do, [Stun] it."

- No ruling found (2026-12-19). Engine reading: the unit is played by its owner at the
  chosen battlefield whatever their units there, then stunned.
  Scenarios `last-cards/they-play-the-unit-there-stunned`, `last-cards/no-unit-chosen`.

## Chronobreak (Radiance, spell)

"As an additional cost to play this, pay any amount of Power. Banish that many units you control, then for each, its owner plays that unit back to the same location or to their base, ignoring its cost. (You choose the order.)"

- No ruling found (2026-12-19). Engine reading: the amount of Power is chosen and paid as
  the spell is played (a countered one has cost it); as it resolves that many different
  units are banished, then each is played back by its owner, to the same location or to
  their base, as that player chooses.
  "Any amount" has no limit (settled 2026-12-28): more Power than units in play may be paid,
  since units may still be played before it resolves; with fewer units than that, all of them
  are banished. Scenario `last-cards/more-power-paid-than-units-in-play`.
  Scenarios `last-cards/two-units-banished-and-played-back`,
  `last-cards/played-back-to-its-base-instead`.

## Divine Judgment (Origins, spell)

"Each player chooses 2 units, 2 gear, 2 runes, and 2 cards in their hands. Recycle the rest."

- No ruling found (2026-12-19). Engine reading: players choose in turn order, one object at
  a time; units, gear and runes on the board and cards in hands not chosen are recycled
  (legends, battlefields and facedown cards are not).
  Scenario `last-cards/two-of-each-kept-the-rest-recycled`.

## Dancing Grenade (Unleashed, spell)

"Deal 2 to a unit. Its controller may play this spell again for [Rainbow]. If they do, this deals 1 additional Bonus Damage for each time this spell has dealt damage this turn."

- No ruling found (2026-12-19). Engine reading: the replay is a new play by that controller
  (new target, on the chain); the count is by card name over the turn.
  Scenarios `last-cards/its-controller-plays-it-again`, `last-cards/its-controller-declines`.
- With no unit left once the damage is dealt, the spell has nothing to choose and can't be played
  (355.8): it is not offered. Scenario `last-cards/not-again-without-a-unit`.

## Endless Riches (Vendetta, gear)

"Skip your Draw Phase. You may play cards from your trash. If a card would go to your trash from anywhere other than your Main Deck, banish it instead."

- No ruling found (2026-12-19). Engine reading: the card drawn this turn is banished with
  the hand; trash cards are played for their own costs at their own speed (a card with [Flow]
  for its Flow cost or for its own, as the player chooses); the gear itself is banished when
  it would go to the trash. Scenarios `expiry-and-places/a-flow-card-for-its-own-cost`,
  `expiry-and-places/a-flow-card-for-its-flow-cost`.
  Scenarios `last-cards/hand-and-trash-banished-then-burn`, `last-cards/no-draw-and-a-spell-from-the-trash`.

## Svellsongur (Spiritforged, gear)

"As this is attached to a unit, copy that unit's text to this Equipment's effect text for as long as this is attached to it."

- No ruling found (2026-12-19). Engine reading: the unit has its printed keywords, triggers,
  abilities, cost changes, prohibitions and auras once more.
  Scenarios `last-cards/the-unit-text-works-twice`, `last-cards/once-without-it`,
  `expiry-and-places/the-aura-copied-too`.

## Neeko, Blending In (Radiance, unit)

"If Neeko is in your deck, choose up to 3 different legends in addition to your starting legend. When you play me, choose one of those legends and add it to your Legend Zone while I'm on the board."

- No ruling found (2026-12-19). Engine reading: the legend arrives ready, with its abilities,
  and leaves when Neeko leaves the board; a legend already added is not offered again.
  Scenarios `last-cards/a-legend-added-while-it-stays`, `last-cards/the-legend-leaves-with-it`.

## Patched Porobot (Vendetta, unit and gear)

"(I enter exhausted.) When you play me, if you control 3 or more other gear, draw 1."

- Printed type line "Unit Gear": Riot's card gallery describes the scan as "Riftbound Unit,
  Gear: Patched Porobot" (read 2026-12-25), and card sites list both types. The first card
  of two types (rule 178: it has the properties of both). No ruling on it found
  (2026-12-25). Engine reading: a unit that what reads gear sees too, not an Equipment;
  "other gear" never counts itself. Scenarios `unit-gear`.

## Kato the Arm (Spiritforged, unit)

"… give another friendly unit my keywords …" (errata)

- Errata: "another" was added, so Kato cannot choose himself. Engine reading (2026-12-26):
  the target is `other_friendly_unit`.

## Zhonya's Hourglass (Origins, gear)

"If a friendly unit would die, kill this instead. Heal that unit, exhaust it, and recall
it." (errata)

- Errata: the saved unit is healed, as with Sett, The Boss. Scenario `would-die/saved-from-lethal-damage-is-healed`.
- With several friendly units dying at once it saves one, chosen by its controller (rule
  373). Scenario `would-die/one-ward-two-deaths-its-controller-chooses`.

## Threshold of the Gray (Vendetta, battlefield)

"When combat starts here, the attacker and defender each [Add] {1}."

- An ability that adds resources is not put on the chain: it resolves at once and cannot be
  reacted to (rules 430.2; the reminder text of Add: "Abilities that add resources can't be
  reacted to."). That holds for a triggered one that makes each of several players Add. Scenario `combat-start-here/attacker-and-defender-each-add`.

## Kennen, Storm of Shuriken (Vendetta, unit)

"When I conquer, give a spell in your trash [Flow] equal to its cost this turn."

- A spell that already has a [Flow] of its own then has two this turn: the printed one and
  one equal to its cost. Its player chooses which to pay as it is played (Lightning Rush,
  cost {1} with [Flow] {2} and a Power, may be played from the trash for {1}); either way
  it is banished after. Scenario `forge/shuriken-flow-on-a-flow-spell`.

## Nocturne, Horrifying (Origins, unit)

"As you look at or reveal me from the top of your deck, you may banish me. If you do, you
may play me for [Rainbow]." (errata)

- Errata: a reveal counts as a look does, and the card is banished first. The engine asks
  once the look or the reveal is over, for a card still in the deck or the trash: "banish and
  play" or "banish only"; the card is banished as the ability resolves, then played if its
  Power is paid. One drawn by the same effect is in hand and is not asked. Scenarios
  `kills-and-costs/seen-on-top-i-am-played`, `seen-on-top-banished-and-not-paid`,
  `revealed-from-the-top-i-am-played`.

## Dazzling Aurora (Origins, gear)

"At the end of your turn, reveal cards from the top of your Main Deck until you reveal a
unit and banish it. Play it, ignoring its cost, and recycle the rest." (errata)

- Errata: the unit is banished, then played from there; one that cannot be played stays
  banished. Scenario `repeats-and-control/reveal-until-a-unit-and-play-it`.

## Jax, Unmatched (Spiritforged, unit)

"Your Equipment everywhere have [Quick-Draw]." (errata)

- Errata: not only the Equipment in hand. One played from the trash, the banishment or the
  deck by an effect has [Quick-Draw] too and is attached as it is played. The block is an
  aura with `at: everywhere`.

## Heimerdinger, Academy Instructor (Radiance, unit)

"If you would play a unit token to a location while I'm at a battlefield, you may play a
3 Might Mech unit token to that same location instead."

- "You may": its controller is asked as an instruction plays unit tokens, once for all the
  tokens of that instruction (not token by token). Scenarios `second-show/gadgeteer-mech-instead`,
  `second-show/gadgeteer-mech-declined`.
- "That same location" is where the token replaced was to enter, not where Heimerdinger is: for
  Royal Guard played to the base ("here"), the Mech enters the base. Scenario
  `second-show/gadgeteer-mech-where-the-token-was`.

## Shady Spectacles (Vendetta, gear)

"As this is attached to a unit, choose another friendly unit. The equipped unit becomes a
copy of that unit for as long as this is attached to it."

- Its own Equip chooses the unit copied with the unit equipped. Attached by another card's
  effect, the choice is an ability of the Equipment that goes on the chain (an
  approximation: "as" gives no time to react). Scenarios `copy/spectacles-copy-while-attached`,
  `copy/spectacles-attached-by-an-effect`.

## Blighted Battleaxe (Unleashed, gear)

"At the end of your turn, if I didn't conquer this turn, unattach this and deal 4 to me."

- "This" is the Battleaxe: no other Equipment of the unit may be detached in its place.
  Scenario `meta/battleaxe-unattaches-itself`.

## "Do this:" (Ivern, Nurturer; Kharox; the burn relic; the dig-and-empower spell)

- Rules 388-389: "do this: …" after a condition or a "you may" makes a new ability as the
  first one resolves. It goes on the chain, its own choices are made then, and players may
  react to it. The block is `do_this` (rules key `trigger.reflexive`). "For each unit this
  kills, do this: Gain 1 XP" (Alpha Strike) has no choice and is done in place.

## Rules that are easy to read wrong

Not card rulings, but what the Core Rules (2026-10-09) say. Each has a scenario.

- "When you play a spell" triggers once the spell has resolved, never for a countered one
  (350.1, 420.4.a, 426.1.b). Scenarios `you-play/when-you-play-a-spell`,
  `repeat-modes-and-fourth-spell/silvan-countered-spell-is-not-banished`.
- A stunned unit cannot be stunned again and a ready unit cannot be readied again: nothing
  triggers (424.1.a.1, 416.1.b). Scenario `stun-and-later/a-stunned-unit-is-not-stunned-again`.
- A spell played for its Flow cost is banished when it leaves the chain, countered too
  (829.1.b.1). Scenario `counters/a-countered-flow-spell-is-banished`.
- The Rules Text of an attached Equipment is inactive (135.4, 721.2): its [Temporary]
  does not trigger and its Equip cannot be paid again to move it. Scenario
  `audit-fixes/attached-temporary-equipment-stays`.
- An extra turn does not change the turn order (737): an opponent who takes one then
  takes their own turn.
- Bonus Damage is added once to an amount of damage that is split (715.3).
- A declined "once each turn, … you may" was not used (383.3.e.2.b).
- Units that die together do not see each other die (383.2.c.2).
- "Activate the conquer effects" is no conquer: "trigger an additional time" does not
  apply (383.4.g.2).
- Disempower removes one Empowered status (443.1.b).
- A token is not a card: none in a deck (185-186), none counted for Legion or for "cards
  played" (812.1.c).
- A card shown off keeps the Might it had as it was shown (832.1.d.1).
- The cost at the beginning of a trigger's effect ("you may pay {1} to …", "exhaust me to
  …", "you may spend 3 XP to …") is the ability's cost: it is paid as the trigger goes on
  the chain, and is lost if the ability is countered (383.3.b, 740.4.a.2). A cost later in
  the effect is paid as it resolves.
- "When you use an ability" triggers once the ability has resolved, an ability that adds
  resources too (377.2.a).
- A token played is a unit or a gear played: "when you play a unit" sees it (185.2).
  It is not a card played: Viktor, Innovator's "when you play a card on an opponent's
  turn" does not see its own Recruit (185).
  Scenario `tokens-and-discard/a-token-played-is-a-unit-played`.
- An instruction that refers to the target of an earlier one is ignored when that target
  is no longer legal: "Kill a unit at a battlefield. Its controller draws 2." (Hidden
  Blade) draws nothing for a unit recalled in response (359.3.e.5, 359.3.e.14.a).
  Scenarios `linked/*`.
- "At end of turn" made once the Ending Phase has begun is not made (359.3.e.16); "this
  turn" instructions that still wait last until the Expiration step (317.2.c).
- Combat damage: lethal counts the damage a unit will prevent and halves for a unit whose
  damage is doubled; a unit that cannot be dealt damage need not be assigned any
  (467.2.c.4.a, 467.2.c.5, 467.2.c.10).
- Damage is kept per player (142.3): Elder Dragon makes its controller's damage lethal,
  whenever it was dealt this turn, and nobody else's.
- A kill belongs to the player whose instruction it is, after a question asked as it
  resolved too; in "each player kills one of their units", each player kills their own
  (412.1, 429.5.b).
- A copy's cost is the copied card's (206).
- Equipment stays attached, under its own controller, when its unit changes controller
  (718.5.e, 718.5.f).
- A gear played from facedown enters at that battlefield, then is recalled at the next
  cleanup if nothing attached it (152.2, 811.1.d.1.a). Scenario
  `deflect-and-attach/attach-from-facedown`.
- Weaponmaster pays the Equip cost [A] less with everything else it asks ("Spend 1 XP",
  "Kill a friendly unit": the player chooses it), or attaches nothing (821.1.c). Scenarios
  `attach-and-here/weaponmaster-*`.
- An action on a card of a hand that names a kind of card may be declined, the hand being
  private: Rift Herald's Deathknell (128.6). Scenario `lab/riftherald-may-keep-its-hand`.
- Cards recycled together go to the bottom in a random order (417.5).
- A Brush that replaces a Brush keeps the first battlefield to come back (439.7.b.1).
- The units a split damage is dealt to are targets, chosen as the spell is played (355.14):
  Deflect is paid for them and "when chosen" triggers. Scenarios `alpha/alpha-*`,
  `storms-and-dragons/furious-splits-five-damage`.
- A group chosen under a restriction ("units with total Might 4 or less") that no longer
  fits as it resolves: its controller chooses the legal ones kept (355.11.b). Scenario
  `chosen-groups/fox-flame-keeps-a-legal-subset`.
- "Discard 1 to …", "kill me to …", "recycle me to …" at the start of a triggered ability
  is its cost, paid as it is put on the chain (383.3.b, 740.4.a.2); "you may kill a gear.
  If you do, …" is not. Fifteen cards (Mordekaiser, Dominating; Overzealous Fan; Ziggs,
  Explosive; Ekko, Recurrent; Rumble, Hotheaded; …).
- Skyward Strike's "[Level 6] — Stun an enemy unit." chooses its target as it is played,
  only with 6 XP then (824). Scenarios `stun-and-later/skyward-*`.
- The new controller of a spell taken chooses again the mode of its "Choose one —" (752.1),
  and what it chooses is chosen ("when chosen" triggers). Scenario
  `take-spell/reversal-new-mode`.

## Temporal Breach (Vendetta, spell) at Rockfall Path (Spiritforged, battlefield)

"Banish a unit, then its owner plays it to the same location, ignoring its cost." and "Units
can't be played here."

- No ruling found. Read from the rules: a "can't" wins over an instruction, so the unit is
  not played and stays banished. The same holds for any effect that names the place of a unit's play.

## Spinning Axe (Spiritforged, gear)

"[Temporary] (If this is unattached, kill it at the start of its controller's Beginning
Phase, before scoring.)"

- Attached, it is not killed. The table shows "Temporary" on Equipment only while it is
  unattached.

## Dr. Mundo, Expert (Origins, unit)

"At the start of your Beginning Phase, recycle 3 from your trash."

- Three different cards, or as many as the trash holds (359.3.e.11).
  Scenarios `deeds-and-counts/three-different-cards-recycled`,
  `deeds-and-counts/two-cards-recycled-of-three`.

## Irresistible Faefolk (Unleashed, unit)

"When I move to a battlefield, you may move an enemy unit to that battlefield."

- A unit already there can't be chosen: a move goes to another location (355.4.a).
  Scenario `move-destinations/not-a-unit-already-here`.

## Malzahar, Fanatic (Origins, unit), Whirling Twirligig (Radiance, gear), Escaped Grayback (Vendetta, unit)

"Kill a friendly unit or gear, Exhaust: [Action] — [Add] [Rainbow][Rainbow]."

- No FAQ or patch note rules on it (searched 2026-12-28).
- Malzahar may kill himself. He is a friendly unit, and his text does not say "another"; what a
  cost names is not a target (355.10.c), and the costs are paid in any order (357.2): he is
  exhausted, then killed. The Power is added all the same. In the same way the Twirligig may be
  the gear it kills. Scenario `turn-rules-and-deeds/kills-itself-for-its-own-cost`.
- Escaped Grayback may be the unit killed for its own [Empower] too: it only dies. Scenario
  `meta/grayback-may-kill-itself-to-empower`.

## Flash (Proving Grounds, spell)

"Move up to 2 friendly units to base."

- A unit already in its base can't be chosen: a move goes to another location (355.4.a, 355.8).
  Scenario `up-to-n/a-unit-in-its-base-is-not-moved-to-base`.

## Jarvan IV, Exemplar of Demacia (Radiance, legend)

"When you play a gear with [Deploy], you may exhaust me and pay [Rainbow] to move a friendly unit
to that battlefield."

- A unit already at that battlefield can't be chosen (355.4.a). With every friendly unit there,
  the ability has no target and is not asked (355.8). Scenarios
  `deploy-gear/legend-does-not-move-a-unit-already-there`,
  `deploy-gear/legend-with-every-unit-there-is-not-asked`.

## Azir, Sovereign (Spiritforged, unit)

"When I attack, you may move any number of your token units to this battlefield."

- With no token unit elsewhere, "use it?" is not asked: it would do nothing, and an ability not
  used is considered to have not triggered (383.3.a.2). Scenario
  `legend-gear/sovereign-with-no-token-is-not-asked`.

## Angler Wyrm (Radiance, unit)

"Exhaust: Choose an opponent. They must move a unit they control to my battlefield."

- Not used while it is at no battlefield: its move has no destination (355.4), and an ability
  without legal options is not legal to activate (403.3). At a battlefield it may be used even
  when the opponent has no unit to move: that is seen as it resolves. Scenario
  `again-here-and-wards/a-taunt-needs-a-battlefield`.

## Tricksy Tentacles (Unleashed, spell)

"Move any number of enemy units with the same controller and a total Might of 8 or less to a
single location."

- The location is one that none of the chosen units is at (355.4.a), and units that leave no such
  place can't be chosen together (355.16): never one of each location. "The same controller"
  always holds with two players, the only mode there is; a mode with more needs that check.
  Scenario `next-plays-and-spares/no-single-place-for-units-everywhere`.
- A person is asked for the location even when a single one is left. Scenario
  `next-plays-and-spares/the-only-place-is-asked`.

## Encore (Radiance, spell)

"Choose two —"

- The modes may be named in any order, each once; they are done in the printed order. Scenario
  `second-show/second-show-modes-in-any-order`.

## Siphoning Strike (Vendetta, spell)

"Deal 4 to a unit at a battlefield. If you control 7 or more runes, deal 7 to it instead. When it
dies this turn, channel 1 rune exhausted."

- "Instead": one hit of 7, never 4 then 3 (a shield on damage or a "when dealt damage" sees one).
  Scenario `turn-rules-and-deeds/more-damage-with-more-runes`.

## Angle Shot (Spiritforged, spell)

"Choose a unit and an Equipment with the same controller. Attach that Equipment to that unit or
detach that Equipment from that unit. Draw 1."

- The pair must have one controller as it is chosen: a restriction on the targets (355.9), checked
  again as it resolves. It may be the opponent's unit with the opponent's Equipment. Scenario
  `picks-and-reveals/unit-and-equipment-of-one-player`.

## Arise! (Spiritforged, spell)

"Play a 2 Might Sand Soldier unit token for each Equipment you control. Then do this: Ready
up to two of them." (errata)

- The text names no place: its player chooses for each token, their base or a battlefield they
  control (185.2.a, 355.2). The tokens are the same but for where they are: the first two placed
  are the two readied. They enter exhausted and are readied once all are played, so "when you
  ready a friendly unit" (Pirate's Haven) sees both. Scenario `legend-gear/arise-chooses-each-place`.

## Ava Achiever (Origins, unit)

"When I attack, you may pay [Mind] to play a card with [Hidden] from your hand, ignoring its
cost. If it's a unit, play it here." (errata)

- The hand is private: the ability may be paid for with no such card in it, and then does nothing
  (128.6). It is offered all the same.
- A unit is played here: the base is not offered. Scenario
  `picks-and-reveals/pay-to-play-a-hidden-card-here`.

## Hungry Wolf (Vendetta, unit)

"[Order]: Ready me and give me +1 Might this turn. Use only if you've chosen an enemy unit this
turn and only once each turn."

- Any spell or ability of yours that chose an enemy unit counts, a legend's or a gear's too: the
  text does not say which, as Ezreal, Prodigal Explorer's does ("with spells or unit abilities").
  An enemy gear chosen does not count. Scenarios `turn-rules-and-deeds/an-enemy-chosen-by-a-gear`,
  `turn-rules-and-deeds/an-enemy-gear-is-no-enemy-unit`.

## Maduli the Gatekeeper (Unleashed, unit)

"[Chaos]: Move me to an occupied enemy battlefield if my Might is greater than the total Might of
enemy units there."

- "Occupied": a unit is there (170). A player loses control of a battlefield without units in the
  next cleanup of an open state (190.4.c), and the ability is used in one: an enemy battlefield
  always has a unit then.

## Repulse (Unleashed, spell)

"Choose a friendly unit at a battlefield. Counter an enemy spell or ability that chooses it and no
other friendly unit."

- A friendly gear the spell chooses too does not matter: only another friendly unit does. A "unit"
  is one on the board (133.3.a). Scenarios `spent-buffs/push-away-counters-a-lone-target`,
  `spent-buffs/push-away-with-a-gear-chosen-too`.

## Skyward Strike (Unleashed, spell)

"Move an enemy unit. [Level 6][>] [Stun] an enemy unit."

- No FAQ, patch note or rule says it (searched 2026-12-29). Read from the text: two instructions,
  each with its own choice, and the second does not say "another" as cards that want two different
  units do (Defiant Dance: "a unit … and another unit"). The unit moved may be the one stunned.
  Scenarios `stun-and-later/skyward-stuns-the-unit-moved`, `stun-and-later/skyward-level-stuns`.

## Undying Legion (Unleashed, unit)

"[Legion][>] You may play me from your trash for {3}[Fury]."

- Not [Flow]: nothing banishes it, and it goes to the trash again when it dies. Scenario
  `spent-buffs/legion-plays-from-the-trash`.

## Last Caress (Radiance, spell)

"The next unit you play this turn (even from face down) can be played to any battlefield. When
you play it, [Buff] it."

- A unit played from face down normally goes to the battlefield it is hidden at. Under Last
  Caress it may go to any: the player chooses. Position `{rad-154-167}: from face down`
  (`positions/spells.json`).

## Monastery of Hirana (Origins, battlefield), Wildclaw Shaman (Origins, unit)

"When you conquer here, you may spend a buff to draw 1."

- "Spend a buff to …" is a cost: the buff is gone as the ability is put on the chain, before
  anyone may react (383.3.b). A buff given in reaction does not pay for it. Scenario
  `buffs/a-spent-buff-is-paid-first`.

## Overt Operation (Origins, spell)

"For each friendly unit, you may spend its buff to ready it. Then buff all friendly units."

- It chooses nothing as it is cast: each buff is spent or kept as the spell resolves, so "when you
  choose me with a spell" does not trigger. Scenario
  `next-plays-and-spares/buffs-spent-to-ready-then-all-buffed`.

## Irelia, Graceful (Spiritforged, unit), Ezreal, Prodigy (Spiritforged, unit), Risen Altar (battlefield)

"… cost {1} or [Rainbow] less."

- The player chooses which of the two as they pay. When only one can be taken off, or only one of
  the two prices can be paid, that one is. Scenarios `seen-in-play/less-energy-or-less-power`,
  `seen-in-play/less-energy-chosen`, `seen-in-play/less-power-is-the-only-way`.

## Loyal Pup (Spiritforged, unit)

"When you defend at a battlefield, you may move me there."

- Once a combat: the Pup that joins the combat becomes a defender, which is not "you defend" again.
  It is not asked when it is there already. Scenarios `seen-in-play/defending-once-a-combat`,
  `seen-in-play/not-asked-where-it-is`.

## Rell, Magnetic (Spiritforged, unit)

- The Equipment is chosen in hand as the ability resolves: until then the opponent does not see
  which card it is.

## Rengar, Pouncing (Spiritforged, unit)

"[Reaction] (Play any time, … including to a battlefield you control.)"

- A battlefield its player controls is a legal place while they defend there: the unit joins the
  combat as a defender. The same goes for a unit token. Scenarios
  `seen-in-play/played-where-its-player-defends`, `seen-in-play/a-token-where-its-player-defends`.

## Mageseeker Warden (Origins, unit), Rockfall Path (Spiritforged, battlefield) and unit tokens

- A token is played (185.2.a): where its player can't play units, it can't be placed; one that must
  be played "here" is not played. The Warden stops effects from readying enemy units and gear, not
  runes or legends. Scenarios `seen-in-play/no-token-where-units-cant-be-played`,
  `seen-in-play/no-token-here-where-units-cant-be-played`,
  `seen-in-play/runes-are-readied-all-the-same`.

## Ruin Runner (Spiritforged, unit)

- "Can't be chosen" does not stop what chooses nothing: "Deal 3 to all units in bases" and "Kill
  all units" reach it (355.9.b). Scenario `seen-in-play/a-group-reaches-what-cant-be-chosen`.

## Hidden spells and the units they play

- What a card played from face down chooses is at its battlefield, and a unit it plays is played there
  (811.1.d): Sprite Call and Guards! ask for no place, Bone Skewer chooses its battlefield, Here to
  Help plays its unit there. "At a different location" is the card's own word: Resonating Strike
  brings a unit from elsewhere to its battlefield, and the second unit of Smoke and Mirrors is
  elsewhere. Scenarios `seen-on-the-table/a-hidden-*`.

## Thrill of the Hunt (Unleashed, spell)

- "To any battlefield" leaves the base out. Scenario
  `seen-on-the-table/any-battlefield-is-not-the-base`.

## Temptation (Spiritforged, spell)

- The repeat chooses its unit and where it goes (820.2). Scenario
  `seen-on-the-table/a-repeat-has-its-own-destination`.

## Remember the Fallen (Radiance, spell) and Clairvoyance (Vendetta, spell)

- Each card picked is played, its place asked, before the next one. Scenario
  `seen-on-the-table/three-units-back-each-to-its-place`.
- "In any order": every card kept is placed, one question after the other (437). Scenario
  `seen-on-the-table/three-kept-cards-are-put-in-order`.

## Renekton, Butcher of the Sands (Vendetta, legend)

- The ready runes recycled for his Power are exhausted first: their Energy stays in the pool.
  Scenario `picks-and-reveals/power-paid-adds-that-much-energy`.

## Riven, Shattered (Vendetta, unit)

- "Deal 2 to it for each Equipment" is one instance of damage (418.8): Bonus Damage is added once.
  Scenario `again-here-and-wards/damage-for-each-equipment-on-me`.

## Battlefield Armorer (Radiance, unit)

- "Return it" finds the gear in the trash. Scenario
  `seen-on-the-table/a-dead-gear-comes-back-to-hand`.

## Seraphine, Inspiring (Radiance, unit) and Firebrand Raider (Radiance, unit)

- "Exhaust all friendly units" exhausts them at the same time. No official ruling was found: this is
  our reading. Scenario `seen-on-the-table/a-group-is-exhausted-at-the-same-time`.
- "Other units enter ready" is for every player's units. Scenario
  `seen-on-the-table/other-units-enter-ready`.

## Ivern, Friend to All (Unleashed, unit)

- The tag he gains is one of the four among your units. Scenario `seen-on-the-table/a-gained-tag-counts`.

## Cursed Sarcophagus (Unleashed, gear) and Rift Herald (Unleashed, unit)

- A unit that can't be paid for as the effect resolves is not offered. Scenario
  `seen-on-the-table/a-unit-too-dear-is-not-offered`.
- Rift Herald's unit is chosen in hand as the Deathknell resolves, and may still be declined (128.6).
  Scenario `seen-on-the-table/a-unit-in-hand-may-be-kept-as-it-resolves`.
