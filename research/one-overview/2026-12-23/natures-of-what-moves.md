# The seven natures, tried on what is not at rest (2026-12-23)

The first try (natures-and-questions.md) was on things at rest, and the natures gave little. This one takes four things
that run or act, each read from its own source.

## A flow: how a package reaches a user

Read from the conveyor's `arch-release.yml` and `arch-repository.yml` on main. Each step carries its nature.

```mermaid
flowchart LR
  recipe(["a wish: the PKGBUILD in the release"]) --> build[["runs: build in a clean Arch container"]]
  build --> package["at rest: the package, unsigned"]
  package --> list[/"evidence: arch-packages.sha256"/]
  list --> collect[["runs: arch-repository takes it and checks the sum"]]
  package --> collect
  collect --> sign[["runs: sign, the only step with the key"]]
  sign --> signature[/"evidence: the signature"/]
  signature --> shelf[("place: the served repository")]
  shelf --> install[["runs: install as a person would"]]
  install --> proof[/"evidence: the version installed is the one taken"/]
```

## A phone's run

Read from google-walleye-lab, research modem-run-42-stays-up.

```mermaid
flowchart LR
  wish(["a wish: does the modem stay up?"]) --> keeper{{"acts: the lab's keeper"}}
  keeper --> run[["runs: 27 steps, an image started from memory"]]
  image["at rest: the image, by its sha256"] --> run
  run --> phone[("place: the Pixel 2")]
  phone --> lines>"arrives: the phone's own log lines"]
  lines --> found[/"evidence: up past 120 s, 61 services"/]
```

## A service and a role

- **The package repository as served.** One name, three things: a place (the address), what lies in it (packages, at rest) and
  the job that fills it (runs, now and then). Asked "is it still true?", each gives another answer: the address answers or not,
  a package has a version, a job last ran on a day. The map shows only the first.
- **An agent's role** (ideal-agent's card research-lead). The card is a wish written down. A session that plays it runs. Who
  acts is the session under that name. The map shows the plugin that carries the card, and none of the three.

## What this changes

- Both flows have one skeleton: a wish, someone who acts, something that runs, what it leaves at rest, where, and what was
  observed. The first flow has five of the seven natures, the second all seven. The first verdict, that they give
  only shapes, was true of the map and not of the natures.
- So the natures answer a question our map does not ask: **how does it get from a wish to something proven?** They give the
  drawing its order, and they show a gap at once. A run with no evidence after it, or a result with no wish before it, stands
  out as a missing box.
- For the question the map does answer, "what is there and what is it tied to", they still give no grouping. A reader looks for
  phones or packages.
- What to do with it: flows as a second kind of drawing beside the web. Each step would be a row (its flow, its nature, what it
  is, what comes next), drawn by the same renderer. It is the item `flows-by-nature`. It waits for the author's word, because it
  is a new kind of page and somebody has to keep the steps true.

## The release as a picture

Drawn by `web/`'s renderer without a change to it, on a layout of its own ([release.rkt](flow/release.rkt)): each nature is a
column, and time runs down.

![How an Arch package of ours reaches a user, by nature](flow/release.svg)

What it shows at a glance:

- **A missing box.** Nothing in the conveyor's files says who makes a release. The box is drawn dashed.
- **A wait.** Nothing ties a new release to the round that takes it. The round starts by itself every six hours, or when
  somebody starts it, so a package can wait that long.
- **Three things observed on the way:** the sums, the signatures and the version installed. The first two are each read by a later step; the
  last one ends the flow.
