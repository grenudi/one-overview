# How this overview works

Two minutes. The decision with what was rejected: `tad q about --subject one-overview`.

```mermaid
flowchart LR
  homes[("the homes on GitHub")] -->|"their line, what they are built with, run, follow and fork"| gather["overview gather"]
  person(["a person or an agent"]) -->|"which group, which sort, the few ties no file states"| rows
  gather --> rows[("the rows here")]
  rows -->|"ikb compose"| pages["OVERVIEW.md and one page per group"]
  homes --> check["overview check, once a day"]
  rows --> check
  check -->|"red: something is missing or out of date"| person
```

**For whom.** The author, who wants the whole at a glance. A stranger, who wants to know what a project is for. An agent, which
asks where something lives: `tad q what --name NAME`. Someone who wants one tool goes to its own repository and never needs this one.

**What is kept here.** Only what no other place says: the group a thing is in, its sort, whether it is active, and the few ties
that no file states, each with its reason. The one line about a thing is its home's own line. To change it, change the home.

**The ties.** Four between our things, and one to others:

| Tie | Read from | Typed here |
|---|---|---|
| is built with | `Cargo.toml` | when it is not a crate: a phone's lab and its kernel |
| runs | the workflows a workflow calls | a program that starts another |
| ships | the package repository's own list | what a bundle carries |
| follows | `idealkb.toml` | - |
| is a fork of | GitHub | - |

"Is kept in" is not a tie but the link itself. "Shares a format with" is left out until two of our tools do so.

**The seven natures.** They do not group our things: more than half of them, tools, libraries and bundles alike, are "a thing at rest".
They help in one place. Each sort of thing (tool, fork, study...) names its nature once, and the drawings take their shapes
from it, so a repository never looks like a program. They also keep us from drawing a repository as if it were the tool in it.

**The eleven questions.** An overview needs five for every thing: which one are you, what are you, where are you, why are you
here, what do you touch. A sixth in part: are you still true (active, paused, an idea, retiring). The other five belong to the
thing's own home: who answers for you, how do I ask you, where did you come from, who may change you, how do we know. An answer
copied here would be a second copy, and those are the ones that change.

**Fresh how.** Once a day `overview check` reads every public repository of our accounts. It fails when one is on no page, a home
is gone or archived, or a home says something else than it did. It sees only the accounts listed in `accounts`, only public
things, and only ties a file states. A tie typed here is checked by nobody but its reader.

**The other maps.** [linux-phone-oco's MAP.md](https://github.com/linux-phone-oco/docs/blob/main/MAP.md) stays: it says where
things are inside that project. Its [picture of tools and bundles](https://github.com/linux-phone-oco/docs/tree/main/research/tools-and-bundles-picture)
stays as dated research, and the living picture is here. Its `rhizoid.graph.toml` stays the owner of which pin follows what.

**Scribble.** Tried on the same page. See the research `scribble-for-overview`: it can write these pages as well as our query
does, and its prose is nicer to write, but it needs Racket (718 MB) for what is already done here without it.
