# AGENTS.md - one-overview

**Owner**: the builder that keeps this repository, whichever session holds it, its session titled
`b-oo-o--builder--one-overview--owner`; another session sends it the change - a message, or an upstream item naming
grenudi/one-overview - and does not land here itself, but for placing its own new thing (below).

One map of everything we make. This is a tad base with a small Rust program; how it works is in DESIGN.md.

**discarded-archived-fruitless-chuanqisun-tryout: tried and found of no use for us; view only, do not change, fix or build on it.** It is all in `docs/discarded-archived-fruitless-chuanqisun-tryout`
and stays as it is; the living view is `web/`, in Racket (`tad q row --id 2026-12-28-discarded-archived-fruitless-chuanqisun-tryout`).

| To know | Ask |
|---|---|
| what a thing is, where it lives, what it uses and what uses it | `tad q what --name NAME`; its owner is the **Owner** line of its home's own AGENTS.md |
| the whole, one group, or one thing with all its ties | OVERVIEW.md; docs/web/README.md, docs/web/group-GROUP.md, docs/web/thing-NAME.md |
| where each place stands now: in progress, waiting and on whom, next | `make now`, then `tad q now-places` and `tad q now-facts`; the last scheduled reading is on the branch `now` (DESIGN.md, "Now") |

## When you make something new, or end something
In the same piece of work as the new thing, on a branch here:
1. `ikb place --id NAME --group GROUP --sort SORT --repo OWNER/NAME` (`--path DIR` for one tool in a repository). Something
   that ended: `ikb rest --repo OWNER/NAME --why "..."` after `ikb remove things_made --key NAME`.
2. `make gather`: reads its line and its ties from its home, and writes the pages. A tie of yours that docs/web/judgements.md calls new: say how it
   stands with `ikb known-finding`. Commit, then `make land-check`, then `land`.
3. A tie no file states: `ikb relate --from A --kind runs --to B --why "..."`.
4. A thing that belongs to a second group too: a row in `also_in`, by `ikb also-in --thing NAME --group GROUP --why "..."`.

Never type here what the home says. A line that reads badly is changed at its home: the GitHub description, or the
description in its Cargo.toml.

## When the daily check is red
`make missed` says why, a line for each finding, with what to do. A home that says something else: `make gather` and land.

## What must stay out
This repository is public. Name nothing private: no private repository, no machine, no person's affairs - not even to say that it
is private. An account whose membership is not public on GitHub is not listed; ask the author first.

<!-- idealkb:begin - kept by grenudi/ideal-knowledge-base at the release idealkb.toml names: change it there -->
## Finding what is known
Ask a query; never read `data/` or `docs/` to answer - they are the database's files and the pages for people.

| To know | Ask |
|---|---|
| how a subject stands, then all that is known of it | `tad q about --subject S` (`--whole true` for every record in full; `tad q about` lists the subjects, and where a summary is due) |
| the work ahead (an item closed without doing is `--status dropped`, with its note: why, and whose word) | `tad q next` (`--about S` for one subject) |
| what you may take now, and why the rest may not | `tad q ready --for keeper\|builder\|research` (`--show ready` for the picks only) - the one picking query; a brief names it and carries no picking SQL. An item `--witness person` is skipped ("needs a witness") until a person's go is open: `ikb backlog-go --id ID --until "$(date -Is -d +1hour)" --outcomes "if X then it proves Y"` (a go lists its outcomes; they go into the item's note; `--image-sha256` names the image the go covers, exactly 64 lowercase hex, kept as the item's own field `image_sha256` for a gate to read). An item with no rank shows `finding: unranked` and comes first, not last |
| the author's turn as said, with the moment, tied to what it led to | `ikb turn --at "$(date -Is)" --text "his words verbatim" --about ID [--after TURN_ID]` - the base of the question's owner keeps it; `tad q about ID` and `tad q recent` show it |
| a thing, its kind, and its answers to the eleven questions (which are left) | `ikb thing --title T --kind K [--level kind\|variant\|one]`, `ikb answer --thing ID --question q-which --says "..."` (or `--to ROW`; not known yet is said: `--says "not known yet"`), then `tad q unanswered [--thing ID]`; the kinds and the questions are rows (`tad q row --id q-why`), never copied into a skill |
| how far what we send has got, per target and stage | `tad q upstreaming` (`--upstream U`); `tad q upstreaming-counts` for the totals |
| where something is said | `tad q find --text WORDS` |
| one record whole | `tad q row --id ID` |
| what was recorded lately | `tad q recent` (`--days N`) |
| anything else | `tad statements`: every query and record, with its parameters |

At a task's start ask only about its subject (`about --subject S`, or `next --about S`) and act. Every
answer gives each record by its brief, its one line. Read deeper - `row --id`, `--whole true`, a file past
its first paragraph, another subject, `tad statements` - only when a step needs more. Long answers read best
with `--format csv`.

## Recording
Record with `ikb` (`sh bin/install-ikb.sh` once installs it): `ikb --help` lists the records of this base, one line each; `ikb help RECORD` gives the one you need, its options written from `records/*.sql`. Then `ikb RECORD --option value`: long text from a file or stdin (`--found @-`), the id made from the brief, canon done after - never SQL, never by hand. A .sql file of queries/ or records/ is laid out by `tad fmt` (sql-formatter under the folder's `.sql-formatter.json`, the same every time); the ones ikb lays are laid out already, so a base's `tad fmt` leaves them as they are. Each record names what it is about (`--about`) and, for a decision or a research, its brief (the record in one line; the title is the brief of the rest), then land. A change to a row no record covers (a status, a wait, a field of a decision, a source taken away): `ikb set TABLE --key K --field NAME=VALUE`, `ikb remove TABLE --key K` - checked, never `tad sql`. Where `tad q about` says a summary is due for a subject you recorded into, renew it: `ikb summary --about S --says ...` - how it stands now, naming the records that carry it.
A purpose's name is its record's id: made without a date it is cut at 24 characters and said on a line `name ID`; an agent working on it is called ABBR--ROLE--DOMAIN--PURPOSE, which `ikb name --role R --purpose ID [--domain D]` prints (DOMAIN is this repository, or a lane by `--domain`; ABBR is one part per name part: initials, a thing's `--abbr` kept whole - ideal-knowledge-base is ikb).
A thing there are many of with one shape is a row; prose read once in order is a file (README, this entry,
a brief), and a file opens with its own brief: its first paragraph says what it holds. Research is both: its finding a row, its own material - notes, excerpts, measurements - a dated
folder the row names (`--material auto` makes `research/ABOUT/DATE/`); redone, a new row `--supersedes` the old.
Work headed to others (a patch, finding, correction or question for a project, list, wiki, standard, person or another base) is an upstream item: `tad q upstream` shows where each stands; record with `ikb upstream-item --from-work ID`. A prepared series, its cover letter and send notes go in `upstream/DESTINATION/ITEM/` (`--file auto` makes it), or the base's own place for them - any path in the repository, a file or a folder (a contributing base keeps a round's drafts in `actions-taken/N-NAME.md`); never `research/`, which keeps only the material behind it. A patch carried in a fork until its upstream has it names the fork (`--carried-in FORK-ID/BRANCH`; the fork is an upstream of its own: `ikb upstream --fork-of ORIGINAL`); `tad q carried` says which to keep and which to drop at the next rebase. Its tag column - UPSTREAM, FROMGIT, FROMLIST, OURS - is how far the patch has travelled, read off the item's state; the fork's commit subjects carry it as `FROMLIST(item-id): subject` (`bin/check-fork-tags.sh BASE REPO RANGE` finds one that disagrees). A workaround standing in for an upstream fault is marked `WORKAROUND(item-id)` in place and its place goes in the item's `--local-ref`; it ends when the item lands. Move an item on as the replies come (`ikb upstream-state --state accepted --reviewed-by "Name"`), never leave it as it was sent.
A page for people written whole by one query (its `md` column) is a composed page: `ikb composed-page --page docs/composed/NAME.md --query Q --about S --brief "..." [--param V]` records it, `ikb compose` writes every page from its query, and `ikb compose --check` (run it in CI after `tad engine` and `tad canon`; it needs tad's engine installed) fails when a page is not what its query writes or a page under docs/composed/ or one the base's `.composed-pages` lists (every page compose wrote, a path a line; commit it) is named by no row (compose takes that one out, whether it stands in docs/composed/ or in docs/) - never a hand-kept loop; a base lists its pages in docs/composed/README.md, itself a composed page (query page-index); `ikb record`, `ikb set` and `ikb remove` rewrite the pages after canon, so none stands behind its rows. A base that keeps its own tables.toml declares the composed_pages table itself (the release lays none of it). A conflict in a composed page is never merged by hand (a base marks the pages it generates in its own `.gitattributes` lines: `docs/composed/** merge=binary linguist-generated=true`, only where it has such pages): where the base declares `make land-regen`, land takes main's side and writes the page again, so that target runs `ikb compose`.
What docs/ holds: pages for people and never an answer for an agent, which asks a query. They are composed pages only (`docs/composed/`), written by `ikb compose`; tad has had no render since 2026-12-11, so a page headed "Generated from data/ by tad" is old and `sh bin/drop-rendered.sh` takes it out (one a README names stays until it is a composed page). A base's docs/README.md says this and no more.
A value that comes from observing something - a version, a count, a state - is a field with the day it was observed and what it was observed from, or it is not stored and the query asks; a row never carries one without its age.
A decision never edited when it changes: a new one `--supersedes` it whole or `--amends` it in part, says who it binds (`--scope`) and the backlog item that carries it out (`--tracked-by`); `tad q decided` reads where each stands - superseded, in work, carried out, untracked - from that work.
<!-- idealkb:end -->
