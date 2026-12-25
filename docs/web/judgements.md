# What our principles say of this web

Principles of our canon, asked of the ties between our things. A finding is a question with reasons, not a sentence. Each says how sure it is and what would settle it.

![The findings, in red, among the things they concern](pictures/judgements.svg)

## A tool that needs a bundle

A bundle may depend on tools, never a tool on a bundle. A library is a tool here: it does one job and can be used alone. From the canon: [a-tool-needs-no-bundle](https://github.com/creation-guidelines/software-engineering-canon/blob/main/docs/principles.md).

Looked at 58 ties, found 1. How sure: against the principle as it is written. The principle says it in these words. A knowledge base kept beside a tool is no need of the tool, and is not counted.

- **lpoco-lab is built with ideal-agent, a bundle: whoever wants the tool takes all of the bundle with it.** What would settle it: Take the bundle away: does the tool still build, run and pass its tests? If not, what it takes from the bundle wants a home of its own. *To change, said on 2026-12-23: Two functions of the shell reader are taken at the price of the whole bundle; the reader becomes a small crate that both stand on. Tracked at grenudi/ideal-agent, item shell-reader-own-crate.*

## Things that need each other in a circle

Dependencies point downward. In a circle there is no down: none of its things can be built, understood or released first. From the canon: [every-layer-is-a-top](https://github.com/creation-guidelines/software-engineering-canon/blob/main/docs/practices.md).

Looked at 115 ties, found nothing. How sure: worth a look. The practice forbids it. How much harm it does is disputed: programs in circles failed twice as often in one large study, and in another circles harmed least of six signs.

## One thing needed by two routes

Every piece of knowledge has one authoritative home. A thing that is built into another and also started by it is there twice, at two versions. From the canon: [dry](https://github.com/creation-guidelines/software-engineering-canon/blob/main/docs/principles.md).

Looked at 115 ties, found 3. How sure: worth a look. The principle does not speak of versions; this is our reading of it. Two routes to one and the same release would do no harm.

- **google-walleye-lab needs osfact in two ways: it is built with it and it runs it.** What would settle it: Are both the same release? If they can differ, one route is enough. *New: nobody has said how it stands.*

- **ikb needs tad in two ways: it is built with it and it runs it.** What would settle it: Are both the same release? If they can differ, one route is enough. *To change, said on 2026-12-23: It is built with one release of tad and runs whichever tad is on PATH: one question can get two answers. Tracked at linux-phone-oco/docs, item ikb-one-route-to-tad, for ideal-knowledge-base.*

- **surya-lab needs osfact in two ways: it is built with it and it runs it.** What would settle it: Are both the same release? If they can differ, one route is enough. *New: nobody has said how it stands.*

## What cannot be drawn flat

The layout "flat" draws a web so that no two links cross. Where that cannot be, the links between the fewest pairs of things that stand in the way are laid over the rest and marked in yellow. Fewer would not do; which pairs they are is often one choice among several. Where a picture is too thick for that, few are left out instead of the fewest, and the table says how many surely must be.

| Picture | Links | Cannot be drawn without crossing |
| --- | --- | --- |
| the groups | 24 | 1 |
| everything | 179 | 47 or fewer, at least 7 |
| Linux on phones | 102 | 28 or fewer, at least 6 |
| Linux on the desk | 8 | 0 |
| Editing Rust | 10 | 0 |
| How agents work | 46 | 5 |
| Git and packages | 27 | 0 |
| Data and knowledge | 70 | 0 |
| Foundations | 29 | 0 |
| Research and ideas | 5 | 0 |
| Work for other projects | 6 | 0 |

**This is a weak sign, and no finding.** Three programs that each stand on the same three libraries cannot be drawn flat, and that is good sharing. So a yellow link asks for a look at how much is shared there, and says nothing against anybody. How this was tested on our own things: `tad q row --id crossings-and-design`.

## When you know better

A finding that is right as it is, or that is being changed, is said with its reason, and is then shown with it: `ikb help known-finding`. When the finding is gone, the check asks for that row to be taken out.

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)
