# Can the web judge the design it shows?

The material behind the research rows `crossings-and-design`, `signs-of-friction` and `principles-as-code`: what was asked, what
was measured on our own ties on 2026-12-23, what others found, and what stays unknown.

## 1. Drawing without crossings

A graph can be drawn flat exactly when it holds no knot: five nodes each tied to each, or three each tied to the same three
(Kuratowski). Testing is quick. Finding the fewest links to leave out is NP-hard, yet reachable for us: gather knots, find the
fewest links that hit every one, look whether the rest is flat, and repeat. The answer is exact.

| Our data | Ties | Pairs left out | Time |
|---|---|---|---|
| the groups | 19 | 1 | moments |
| Linux on phones and what it is tied to | 46 | 5 | about a second |
| everything | 87 between 85 pairs | 8 | 19 s alone |
| every other group | 2 to 26 | 0 | none |

The time hangs on the graph, not only on its size: two more ties took the first version from 8 s to 59 s. Others solved most, not
all, of graphs of this kind within 20 minutes each, with little success above 12 links left out (Chimani and others, 2018).

The answer was checked against trying every choice on 25 small graphs, and against graphs whose answer is known.

Layers and no crossings together is a harder question (upward planarity, NP-complete), and circles around groups are stricter
again. So the flat layout promises neither: what is used most stands lowest, and no circles are drawn.

## 2. Is a crossing a fault?

No. It is at most a weak sign.

- **Others.** Nobody was found who tied crossings to the quality of a software design. One proposal exists for engineering
  processes (Kortler and others, 2009), tried on one small example, its worth left open.
- **Good design that cannot be flat, in our own data.** lpoco-lab, lpoco-layer and lpoco-bringup are each built with argenv,
  lpoco-manifest and osfact. Three on the same three: Kuratowski's knot, out of right sharing.
- **The best library is the largest cause.** Without argenv 3 pairs are left out instead of 8; in the phones group 2 instead of 5.
- **Faults do not show.** Taking out any one of the three findings of the judgements leaves 8. Taking out all three leaves 7.
- **The worst sign is perfectly flat.** Two things that need each other make a circle, and a circle never crosses anything.

So the page marks these links in yellow, says beside them that this is weak and why, and keeps red for findings with a principle.

## 3. Signs, by how well they hold

All studies are of parts inside one program. None was found for ties between projects, so for us each is an inference.

| Sign | What others measured | On our ties | Used |
|---|---|---|---|
| against a rule somebody declared | a fact, not a guess | 2 | yes, as broken |
| circle | failed twice as often (Windows Server 2003); least harmful of six patterns (19 projects) | 0 | yes, as worth a look |
| two routes to one thing | nothing found | 1 | yes, as worth a look |
| stands on something less stable | instability and real change "quite unrelated" (Linux, Eclipse) | 1, a false alarm: lpoco-attended on lpoco-lab | no |
| much used and using much | strong with a history of changes, opinions split without | lpoco-lab, lpoco-bringup, tad | no: needs history |
| skips a layer | a fault only where layers are declared strict | - | no |
| nobody uses it | nothing on projects; an end program rightly has no users | 7, nearly all end programs; ikb only because a tie is missing | no |
| change together | 40 % and 66 % of flagged cases confirmed | not known yet | later: needs history |
| one thing with many jobs | what practitioners know best | not to be seen in ties | cannot be asked |

What users keep and switch off: Shopify took the privacy checks out of Packwerk, since fixes only moved code about, findings outran
fixes, and nobody finished the lists of accepted ones. They kept it for holding the base layer. Of the tools read, jQAssistant
has a reason and an end date for an accepted finding; import-linter fails when an exception matches nothing.

## 4. What is proper

The canon does not fix a list of layers. every-layer-is-a-top says top is relative, layers form a graph, and the only rule of
structure is that dependencies point downward. hexagonal and clean-onion say inward: the core knows no technology.
stratified-design ends a stack where the language is not ours any more.

The author's picture (libraries inside, programs around, interfaces outside) fits stratified-design and disagrees with hexagonal
in one point: there the innermost is the domain, and a library for arguments such as argenv is outside. Both hold, for they speak of
different things: what is built upon, and what decides.

- **The layer is derived, the role is said.** How deep a thing lies follows from the ties. What it is (a tool, a library, a bundle) no
  tie says. A rule speaks of the role; a drawing uses the depth.
- **They may disagree, rightly.** lpoco-manifest is a library and is built with osfact, a tool: whoever checks a file whose tables
  have several owners stands on each owner. So "a library stands on a tool" is no judgement.
- **Strict layers would be wrong here.** Nearly every program stands on argenv directly, past everything between.

## 5. A principle as code

Can be asked of ties: a-tool-needs-no-bundle; every-layer-is-a-top and enforce-boundaries, as circles and declared directions; dry,
only as two routes to one thing. separation-of-concerns half: what changes together needs the history of changes.
top-layers-decide-which-not-how, solid, stratified-design and hexagonal speak of what is inside a thing, and can be asked where the
web is one program's modules. The others (fail-fast, newtypes, total-functions, names, immutability and their like) cannot be asked of
ties at all.

A judgement names its principle and the canon's page that holds it, the part of it that is asked, which ties it looked at, each
finding with the very ties and in words, how sure it is and what that rests on, and what would settle it. How a finding stands is a row:
right as it is, or to change and where that is tracked, with a reason and a day. A row whose finding is gone fails the check.

It knows neither our base nor pictures. Another web is asked by giving it a web, and roles: which sorts are tools and bundles, and
which ties are needs. One program's modules or one project's crates can be such a web.

## 6. What is missing

| To see | Is missing | Can it be read? |
|---|---|---|
| a tool whose script knows its user (tad's pin mover reads ikb's pin) | ties from scripts | in part: files named in shell; not known how surely |
| a bundle nobody declared (the lpoco family) | the list itself | once it is declared |
| whether two routes are two releases | the version of a tie | built with: yes, from Cargo.toml; runs: from the pins |
| that ikb is used by every base | what ideal-knowledge-base installs | from its install script, or typed |
| what changes together | days of changes in each home | yes, from GitHub; much reading |
| what a thing takes from another | which of its names are used | from the code, with rust-analyzer |
| several jobs in one thing | nothing in the ties says it | no |
