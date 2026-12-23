# Git and packages

Forks and pins kept in step, and packages built, signed and served. [The whole web](README.md)

![Git and packages and what it is tied to](pictures/git.svg)

| Thing | What it is for | Sort | Its ties |
| --- | --- | --- | --- |
| [arch-repository](https://github.com/grenudi/arch-repository) | [grenudi]: a signed pacman repository of packages built and tested by their projects | package repository | runs conveyor; ships lem-arch; ships low-latency-arch; ships rust-ide-one |
| [conveyor](https://github.com/linux-package-distribution-oco/conveyor) | One packaging conveyor every project calls, not copies: signed Arch and Alpine repositories from one declaration | tool | is built with argenv |
| [rhizoid](https://github.com/git-rhizoid/rhizoid) | Rhizoid - fork, own, and sync git dependencies (rhizoid-cuttings) instead of relying on a package manager. | tool | is built with argenv; is built with schema-from-types |
| [rhizoid-log](https://github.com/git-rhizoid/git-rhizoid.github.io) | Design log and progress for the Rhizoid project - decisions, concepts, and backlog, kept the tad way. | knowledge base |  |

Made from the rows; change those, not this page.