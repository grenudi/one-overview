# How this overview works

Two minutes. The decisions with what was rejected: `tad q about --subject one-overview`.

```mermaid
flowchart LR
  homes[("the homes on GitHub")] -->|"their line, what they are built with, run, follow and fork"| gather["overview gather"]
  person(["a person or an agent"]) -->|"which group, which sort, the few ties no file states"| rows
  gather --> rows[("the rows here")]
  rows -->|"ikb compose"| calm["OVERVIEW.md, the calm first view"]
  rows -->|"racket web/"| web["docs/web, the web of relations"]
  homes --> check["overview check, once a day"]
  rows --> check
  check -->|"red: something is missing or out of date"| person
```

**For whom.** The author, who wants the whole at a glance. A stranger, who wants to know what a project is for. An agent, which
asks where something lives: `tad q what --name NAME`. Someone who wants one tool goes to its own repository and never needs this one.

**What is kept here.** Only what no other place says: the group a thing is in and any second one it lies in too, its sort,
whether it is active, and the few ties no file states, each with its reason. The one line about a thing is its home's own line.

**The ties.** Eight between our things, and one to others. What each says and means is a row (`relation_kinds`), shown on
[the web's page](docs/web/README.md#what-the-links-mean). A word is kept only if it is true of real cases: a repository does not
"run" the conveyor, it calls its workflows.

| Tie | Read from | Typed here |
|---|---|---|
| is built with | `Cargo.toml`; for a thing that is one Rust file, the crate around it | files compiled in from another's folder |
| builds | - | a phone's lab and its kernel |
| runs | a script `install-*.sh` that takes a pinned release; a `cargo install --git` in the `Makefile`; a repository graph that pins it at a key of a file | a program that starts another in any other way |
| calls the workflows of | the workflows | - |
| ships | the package repository's own list; an install script that a source lays in its bases (`generic`) | what a bundle or an image carries |
| keeps its records by | `idealkb.toml`, `devicebase.toml` | - |
| is released with | one `version_group` in `release-plz.toml` | - |
| knows | a source's list of its `consumers`; a repository graph's followers (`rhizoid.graph.toml`, read by rhizoid) | code that names another without needing it |
| is a fork of | GitHub | - |

What is read this way was counted at the homes first, and so was what cannot be: `tad q row --id ties-read-at-the-homes`. A program
named in the middle of code is not looked for: most such words are something else.

**The web, and its layers.** [`docs/web`](docs/web/README.md), and [the page to click](https://grenudi.github.io/one-overview/), show the same rows at three levels: the groups, one group with what
it is tied to, one thing with all its ties. Racket makes it, in `web/`, and each folder has one concern:

| Folder | What it does | May use |
|---|---|---|
| `model` | things, relations, clusters; refuses a web that is not whole | nothing of ours |
| `graph` | what is true of any links: whether they can be drawn flat, the fewest that stand in the way, circles | nothing of ours |
| `judgements` | a principle of the canon asked of the web, a module each: what it found, how sure, what would settle it | model, graph |
| `sources` | asks tad, by named queries: the web, the flows, and what the judgements need to be told | model, judgements |
| `views` | what is shown at a level of detail | model |
| `layout` | where everything stands and how the links run: each layout and each way of arrows a module; which pairs may be shown. A drawing in which a circle holds a stranger is refused | model, graph |
| `renders` | one module for each output: SVG, Markdown, the page to click, the rows for the page on Continuous UI | model, layout |
| `documents` | the pages, put together from pieces | all but sources |

**To choose.** On the page to click, a visitor picks what is shown, the layout (a web, layers, columns, flat), how the arrows run
(curved, straight, in lanes) and when links speak. A pair is offered only where its picture says nothing untrue: no thing in a
circle it does not lie in, no link over a third thing; the rest is greyed. The page opens with the one that can be read in the
window and has the fewest links crossing. Racket works out every place before; the page's script only moves parts to them,
gliding from one layout into the next. The address after `#` names what is shown, so a link shows the same picture.

**Nearer.** [A second page](https://grenudi.github.io/one-overview/near/) shows the same things on Continuous UI, a canvas by Sun Chuanqi where a card says more the nearer
one comes, by finger, mouse or hand. Racket only writes the rows it reads (`docs/near/things.json`), and does not know how they are shown;
the page itself is theirs with a small patch, in [`web/continuous-ui`](web/continuous-ui/README.md). Taking it out again is taking out that folder,
`docs/near` and one module.

**What it says of the design.** [The findings](docs/web/judgements.md) are principles of our canon, asked of the ties: a tool that needs a
bundle, things that need each other in a circle, one thing needed by two routes. They are red in every picture, with their reasons.
How each stands is a row (`ikb help known-finding`): right as it is, or to change and where that is tracked. A row whose finding is
gone fails `make web`. Which sorts are tools and which ties are needs are rows too, so another web can be asked the same.
The layout "flat" lets no links cross and marks in yellow the fewest that cannot do else; where a picture is too thick
for the fewest it takes few, and says how many surely must be. That is a weak sign and no finding:
three programs on the same three libraries cannot be drawn flat, and are right to share (`tad q row --id crossings-and-design`).

**Flows.** The page also shows two flows, marked as such: a package's way to its user and a phone's run, each from a wish to
something observed, the seven natures as its groups. Their steps are rows (`tad q flows`), typed from what each names.

A test fails when a layer uses what it may not. A new output is a new module in `renders`, and touches no other.
The relations live in tad and not in Racket: there they are typed, checked, dated and asked by anybody, and a fact has one home.

**The seven natures.** As groups of the web they say little: more than half of our things are "a thing at rest". They give the drawings
their shapes. On what moves they do more: a package's way to its user, or a phone's run, falls into a wish, who acts, what runs,
what it leaves, where, and what was observed. That would be a second kind of drawing ([the try](research/one-overview/2026-12-23/natures-of-what-moves.md)).

**The eleven questions.** An overview needs five for every thing: which one are you, what are you, where are you, why are you
here, what do you touch. A sixth in part: are you still true. The other five belong to the thing's own home: who answers for
you, how do I ask you, where did you come from, who may change you, how do we know. Copied here, they would be second copies.

**Fresh how.** Once a day `overview check` reads every public repository of our accounts. It fails when one is on no page, or a crate
of a home that we show part by part, a home is renamed, archived or gone, a site gives no page, or a home says something else than it did. It sees only the accounts listed, only public things,
and only ties a file states. A tie typed here is checked by nobody but its reader.

## Now

The map says what each place is; "now" says how it lives: what is in progress there, what waits and on whom, what comes next
and what landed lately. Nobody keeps any of it by hand. Every three hours `make now` (`.github/workflows/now.yml`) asks each
home's base its own named queries - `next`, `ready`, `author-waits` - and GitHub the commits of the last week, keeps the answers
as rows with the moment and what they were read from, and draws them: a data file for the page to click, a page for each place
and one that says first who waits and what moves. They go to the branch `now`, never to main: what is gathered is no history of
the work. The page to click asks that one file when it is opened; the button Now (or `#now=1`) marks each place by how it
moved and rings the ones that wait on the author. It says how old the reading is, and older than a day looks old.

```mermaid
flowchart LR
  bases[("each home's base")] -->|"next, ready, author-waits"| read["overview now"]
  commits[("GitHub")] -->|"commits of a week"| read
  read -->|"screened for a public page"| rows[("now_places, now_facts")]
  rows -->|"racket web/main.rkt now"| branch[("the branch now")]
  branch --> page["the page to click, and a page for each place"]
```

**Asking it.** `make now`, then `tad q now-places` and `tad q now-facts` (the last reading is also on the branch `now`, under
`data/`). The rows are not kept on main.

**What may be said.** The homes read are public and so are their bases, yet words written for a team are not all fit for a
public page. `src/public.rs` is closed by default: words with an address, a path, a key, a long number, a session's name, a
capitalised word it does not know, or an account the author keeps off the overview are not shown, only counted. It cannot
tell a name written in small letters. A base that is silent is said to be silent: "not known" is never read as "nothing", and
"nothing" is said of a part of a repository only as "nothing that names it".

**Whose code runs.** A base's named query is SQL that tad runs, and tad lets it read files and the environment. Only our own
public homes are read; the scheduled job's token can only read. Shutting a query in is tad's to give
(`tad q row --id foreign-queries-shut-in`).

**What it does not know.** How close a place is to its purpose: no base says it yet. A home without a base, a fork, and a base
without one of the queries say less, and the page says so. A thing's work is what the bases call by its name (`about`, or a
title that begins with it); the rest of a repository's work is the thing's that is the whole repository. The rows
`how-it-stands` of the bases are not read: they are written per subject, and those named after a thing are weeks old.

**The other maps.** [linux-phone-oco's MAP.md](https://github.com/linux-phone-oco/docs/blob/main/MAP.md) stays: it says where
things are inside that project. Its [picture of tools and bundles](https://github.com/linux-phone-oco/docs/tree/main/research/tools-and-bundles-picture)
stays as dated research, and the living picture is here. Its `rhizoid.graph.toml` stays the owner of which pin follows what.
