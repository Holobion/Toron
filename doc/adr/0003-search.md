# ADR 0003: search the tasks in memory

- **Status:** accepted (Phase 5, story 5.7)
- **Date:** 2027-01-02

## Context

The search covers task titles, descriptions and activity entries. It must work
offline, follow the synchronization, ignore case and accents (the user writes in
French), and treat what is typed as plain text.

What the SQLite build shipped with the PowerSync web SDK 2.7.1
(`@journeyapps/wa-sqlite`, SQLite 3.53.0) supports was tested by running it:

| Question | Finding |
| --- | --- |
| FTS5 | Compiled in every variant, with the `unicode61` and `trigram` tokenizers. |
| Accents | Both can ignore them (`remove_diacritics`): `reserver` finds `Réserver`. |
| Ligatures | Neither folds them: `oeufs` does not find `œufs`. |
| Parts of words | `unicode61` only finds the start of a word. `trigram` finds any part, but needs at least three characters. |
| What is typed | A `MATCH` is a query language: `AND (` is a syntax error, so the text must be quoted. |
| `LIKE`, `lower()` | ASCII only: `É` is not like `é`. |

PowerSync stores the rows as JSON and shows them through views. An FTS5 table
needs its own triggers on PowerSync's internal tables, created outside the schema
given to the SDK and rebuilt whenever that schema changes. Every user would pay for
it at each synchronized row.

The app already holds all the tasks and entries of the user in memory: the
repositories read from a snapshot that a watch query keeps current.

## Decision

**The search runs in Rust on that snapshot**, without SQL or an index table.

- `FoldedText` removes case, accents, ligatures and typographic apostrophes, with
  the `unicode-normalization` crate. The query and the texts are folded the same way.
- What is typed is split at spaces. Each term must be contained in the title, the
  description or an entry of the task. No character has a special meaning.
- `SearchIndex` folds the texts once, when the tasks change while searching. Each key
  pressed only compares strings.

## Consequences

- It works offline, on every platform, and results change with the
  synchronization like any other view. It is tested without a browser.
- Parts of words are found from the first character (`server` finds `Réserver`),
  which gives more results than whole words. Titles come first to compensate.
- No stemming or spelling correction: `cheval` does not find `chevaux`.
- The cost grows with the amount of text. That suits the tasks of one person. If the
  snapshots stop holding everything, or typing becomes slow, FTS5 is available:
  only `SearchIndex` has to change.
