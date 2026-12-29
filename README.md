---
what: one map of everything we make - what each project and tool is for, where it lives, what it uses
kept by: the owner of one-overview (another session sends it the change)
records in: this repository's tad base (data/, through ikb)
branches: ROLE/WHAT, one change each, deleted when it lands; main lasts, and `now`, which only the scheduled job writes
---

# one-overview

**[Open the map to zoom and click](https://grenudi.github.io/one-overview/)**, or [read it here](OVERVIEW.md).
[What each place is doing now](https://github.com/grenudi/one-overview/blob/now/now/README.md), and what waits and on whom: read every few hours.

Everything we make, on one map.

It has one drawing of the whole, then a page for each group with its own drawing and one line on every thing, linked to its
home. Nothing is explained here that a thing's own home explains. If you want one tool, its home is all you need.

| Here | What it is |
|---|---|
| [`OVERVIEW.md`](OVERVIEW.md) | the map |
| [`docs/web/`](docs/web/README.md) | the same as a web of relations: every link says what it means, circles overlap, and `web.html` can be zoomed and clicked |
| [`docs/composed/`](docs/composed/resting.md) | the older repositories nobody works on |
| [`DESIGN.md`](DESIGN.md) | how it works and why, in two minutes |
| [`AGENTS.md`](AGENTS.md) | how to find something with it, and how to keep it fresh |
| `data/`, `tables.toml` | the rows the pages are written from, and what they may hold |
| `queries/`, `records/` | the questions that can be asked, and the ways to record |
| `src/`, `tests/` | the program that reads the homes and says what the map misses |
| `web/` | the Racket that draws the web, one folder for each concern |
| [`rings/`](rings/README.md) | the same things and ties as rings in a window, a native Rust program of its own, on trial |
| [`docs/discarded-archived-fruitless-chuanqisun-tryout/`](docs/discarded-archived-fruitless-chuanqisun-tryout/README.md) | **discarded-archived-fruitless-chuanqisun-tryout: tried and found of no use for us; view only, do not change, fix or build on it** ([view](https://grenudi.github.io/one-overview/discarded-archived-fruitless-chuanqisun-tryout/)) |
| `Makefile`, `.github/workflows/` | the checks of every change, the daily one, and the reading of now |
| the branch `now` | where each place stood when last read; only the scheduled job writes it |
| `research/` | what the design rests on |

The pages are written from the rows and never by hand. Licence: 0BSD.
