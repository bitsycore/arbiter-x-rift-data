# Riftbound card data for Arbiter X

What Riftbound on Arbiter X knows of Riot's cards and rules, apart from the engine that plays them.
The game reads the packs at runtime: nothing here is compiled into a program a player gets.

| Folder | What is in it |
|---|---|
| `cards/` | The card list: names, stats and printed text, one file per set ([cards/README.md](cards/README.md)). Generated. |
| `packs/` | What the game loads: the cards with their behavior and the ban list, the deck lists, the bots' tables. |
| `printings/`, `recognizer/` | The two Rust crates that read the card list and turn card text into behavior, with the wordings read by hand (`recognizer/manual.yaml`). Build-time tools. |
| `rules/` | The rule keys, with their official numbers (`index.yaml`); the few that are the engine's own have none. |
| `docs/` | Where to read the rules ([docs/RULES.md](docs/RULES.md)), their digest, the errata and bans, the rulings on single cards, every card and what is known of it ([docs/CARD_STATUS.md](docs/CARD_STATUS.md), written by `ax.py rift status`). |
| `positions/` | Real cards laid out on the table, with the clicks to do and what must be seen: the client's tests play them. Cards are ids. |
| `scripts/` | The `ax.py rift` commands about cards and decks: the card list from the catalogue (`catalog`), the art pack (`art`), deck lists checked (`decks`), every card's state written (`status`), positions read and written with names (`positions`), the card text counted (`census`, `unread`). |

This repository is a submodule of [arbiter-x-rift](https://github.com/bitsycore/arbiter-x-rift), the
game. It works only in place, as `games/riftbound/data` of an Arbiter X checkout: the recognizer
writes the engine's own card model, and its crates are members of the game's workspace. The game's
README says how to clone all three. A wrong card, a wrong ban or a bug is an issue of
[arbiter-x-rift](https://github.com/bitsycore/arbiter-x-rift/issues).

## Change something

From the root of the checkout:

- **A ban**: one `- Card name` line in `packs/riftbound.cards/bans/standard.txt`.
- **A deck list**: its file in a deck pack, then `python3 ax.py rift decks check` on its folder
  and the bots' tables counted again (`arbiter-x-kernel-rift-cli pack usage`).
- **A card's behavior**: the recognizer or `recognizer/manual.yaml`, then the card pack built
  again. Never the files of `packs/riftbound.cards/cards`, which are written from them.

`python3 ax.py verify` checks all of it.

## Notices

Riftbound's card names, card text and rules text are the property of Riot Games, Inc. They are not
under the project's [MIT license](LICENSE), which covers the code and the words the project wrote itself.
Deck lists come from the public pages named in each pack's `SOURCES.md`. No card image is here:
`ax.py rift art` builds the art pack on your own machine, outside the repository, and it is never
committed or published.

This is a fan project. It is not endorsed or sponsored by Riot Games and does not reflect the views
of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot
Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc.
