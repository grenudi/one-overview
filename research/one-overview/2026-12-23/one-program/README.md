# One program's modules as a second web: osfact

The judgements of web/judgements, unchanged, asked of osfact's modules (linux-phone-oco/lab-tools) at each of its 76 versions on
main up to `13e414f0`, 2026-12-23. Would the code have shown the tangle before a person did? For the circle, yes. For the maker that
reaches into the device, only if somebody had said which modules are the maker's.

| Tangle | In the code since | Grew to | First said by a person | Shown by |
|---|---|---|---|---|
| the device side needs itself in a circle | 2026-11-28, install and log | five modules on 2026-12-12 | 2026-12-20 | need-in-a-circle, with nothing told |
| the maker reaches into the device side | 2026-11-28, pack on install | 11 ties on 2026-12-12 | 2026-12-22 | tool-on-bundle, with the two sides told (`sides.sh`) |

- **At `add64961`, before the cut**, the 11 ties begin in declaration, pack, relations and schema: the same four the design's
  table names, found by hand.
- **After it**, 2 are left, both from schema, which prints the plan's schema. The design knows of them.
- **The two sides were first written down in that design.** With them the rule would have spoken on osfact's first day. Without
  them no judgement saw this tangle: it is no circle.
- **The circle is exact:** install, lease, log, slot, slot_start. The remark of 2026-12-20 counts device in; device needs install,
  but install names device only in a comment.

Circles nobody had written down, found on the way:

| Circle | What it is |
|---|---|
| distro, pinned | new on 2026-12-23 (`84c5d4db`): pinned takes one helper, check_date, from distro, which holds pinned's type |
| pkgformat, apk, deb; boot, android_bootimg | the interface names its own adapters, to choose one |
| mechanism, nfpm | not looked into |

So of five circles one was the tangle, one is a helper without a home of its own, two are a common shape and mostly harmless.

What the code could not see, of what people found in osfact: a plan built by two routes, a step rendered twice, check policy in main,
processes without an owner, a stale README, and one job done in two crates. None of these is a tie between modules.

Two limits. The exact search for what cannot be drawn flat did not end within two minutes on 36 modules with 99 ties: it is for webs
as thin as our map. And `src/main.rs` here reads ties only from a crate whose modules lie side by side.

To run it: `cargo build`, then `module-ties FOLDER... | racket judge.rkt $(sh sides.sh)`, a folder of sources for each version.
[osfact-timeline.txt](osfact-timeline.txt) has a line for each version at which something changed.
