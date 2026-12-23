# Layouts to choose in the page: where it stands (2026-12-23, stopped by a usage limit)

Unfinished, on branch research/layouts-to-choose; main is untouched and works. The ask: the Top's message on layouts, the
author's turn 2026-12-23-030418.

Done here: flows as rows (tables flows, flow_steps, flow_ties, flow_kinds, flow_columns; five queries; web/sources reads them),
and web/layout cut anew: placed (what a layout gives, and the stranger test), path (runs, misleading, crossings), layouts
sprung, layers, columns, routers curved, straight, lanes, untangled (fewest crossings by reordering), choices (which pairs are offered).

Measured before the stop (wrong = links over a thing they do not concern): lanes 0 wrong in every layout of groups, git, data,
phones, release and phone-run; curved 0 wrong in the web always, in layers and columns not always; straight mostly wrong
but for small webs. The flows have 0 crossings in layers and columns. "everything" was not measured: it took over 100 s.

Left, in order:
1. "everything" is too slow: find where the time goes (sprung with five widths, or lanes with four-turn ways).
2. web/renders/svg.rkt was just rewritten (scene->places, key?, transforms) and has not been tried; web/documents/pictures.rkt and
   pages.rkt still call the old scene API (use choices' picture-scene and views-of).
3. The page: Show, Layout, Arrows, Labels as selects; views as data from scene->places; things move between layouts; the choice in
   the address; an unoffered pair disabled; it opens with the fewest crossings that is readable in the window; flows marked.
4. Tests for each new module, web/tests/layers.rkt and the old layout tests brought along; a canon review; make web; land.
measure.rkt here prints wrong and crossings; it reads the old choices API (pairs of name and function) and needs a line changed.
