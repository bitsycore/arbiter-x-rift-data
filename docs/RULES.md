# Riftbound rules: where to read them

The rules are Riot's. The project keeps no copy of them: read them online at the links below.
What the engine took from them is in the documents of this folder.

## Official rules

- Core Rules, the current version (2026-10-09, effective 2026-10-16), as text:
  <https://riftbound.gg/rules/core-rules/> (word for word the same as Riot's PDF).
- Glossary (keywords and game actions, an older revision, 2026-07-16):
  <https://riftbound.gg/rules/glossary/>.
- Every earlier Core Rules and Tournament Rules version, as text (community archive):
  <https://github.com/benediktwerner/riftbound-archive>.
- Rules news (patch notes, errata, ban lists, tournament rules changelogs):
  <https://playriftbound.com/en-us/news/announcements/>. Each document,
  with its dates: [tournament-errata-bans.md](tournament-errata-bans.md), section 1.
- Card gallery: <https://playriftbound.com/en-us/card-gallery/>.

## How the project uses them

- **Rule keys** ([rules/index.yaml](../rules/index.yaml)): the engine names rules by stable keys,
  each mapped to the official numbers of the current Core Rules (numbers change with each
  update; keys never do). Code and scenarios cite keys.
- [core-rules-summary.md](core-rules-summary.md): the Core Rules digested for the engine, with
  their numbers.
- [tournament-errata-bans.md](tournament-errata-bans.md): tournament rules, every erratum and
  ban list, with dates.
- [card-rulings.md](card-rulings.md): what FAQs, patch notes and rules say about single cards,
  and how the engine follows each.
