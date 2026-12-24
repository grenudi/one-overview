# Git and packages

Forks and pins kept in step, and packages built, signed and served. [The whole web](README.md). [What the links mean](README.md#what-the-links-mean).

![Git and packages and what it is tied to](pictures/group-git.svg)

| Thing | What it is for | Sort | Closer |
| --- | --- | --- | --- |
| [arch-repository](https://github.com/grenudi/arch-repository) | \[grenudi\]: a signed pacman repository of packages built and tested by their projects | package repository | [its ties](thing-arch-repository.md) |
| [conveyor](https://github.com/linux-package-distribution-oco/conveyor) | One packaging conveyor every project calls, not copies: signed Arch and Alpine repositories from one declaration | tool | [its ties](thing-conveyor.md) |
| [rhizoid](https://github.com/git-rhizoid/rhizoid) | Rhizoid - fork, own, and sync git dependencies (rhizoid-cuttings) instead of relying on a package manager. | tool | [its ties](thing-rhizoid.md) |
| [rhizoid-log](https://github.com/git-rhizoid/git-rhizoid.github.io) | Design log and progress for the Rhizoid project - decisions, concepts, and backlog, kept the tad way. | knowledge base | [its ties](thing-rhizoid-log.md) |

These lie here too:

| Thing | What it is for | Sort | Closer |
| --- | --- | --- | --- |
| [land](https://github.com/grenudi/ideal-agent/tree/HEAD/crates/land) | The current branch to main, read back: what cannot land refused before a push, checked by GitHub or here on the merged tree, released - with the check that a data file names its schema | tool | [its ties](thing-land.md) |

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)
