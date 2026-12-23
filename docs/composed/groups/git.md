<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# Git and packages

Forks and pins kept in step, and packages built, signed and served. [The whole map](../../../OVERVIEW.md)

```mermaid
flowchart LR
  subgraph this["Git and packages"]
    arch_repository[("arch-repository")]
    conveyor["conveyor"]
    rhizoid["rhizoid"]
    rhizoid_log[("rhizoid-log")]
  end
  arch_repository -.->|calls the workflows of| conveyor
  argenv["argenv"]
  lem_arch["lem-arch"]
  low_latency_arch["low-latency-arch"]
  rust_ide_one["rust-ide-one"]
  schema_from_types["schema-from-types"]
  this -->|built with by 2| argenv
  arch_repository ==>|ships| lem_arch
  arch_repository ==>|ships| low_latency_arch
  arch_repository ==>|ships| rust_ide_one
  rhizoid --> schema_from_types
```

A plain arrow reads "is built with". A box is a program, a library or a package; a drum is a place, such as a repository; a rounded box is a rule or an idea; a slanted box is a study. An arrow from the whole frame counts how many things in it use what it points to.

| Thing | What it is for | Sort | Uses |
|---|---|---|---|
| [arch-repository](https://github.com/grenudi/arch-repository) | [grenudi]: a signed pacman repository of packages built and tested by their projects | package repository | calls the workflows of conveyor, ships lem-arch, ships low-latency-arch, ships rust-ide-one |
| [conveyor](https://github.com/linux-package-distribution-oco/conveyor) | One packaging conveyor every project calls, not copies: signed Arch and Alpine repositories from one declaration | tool | built with argenv |
| [rhizoid](https://github.com/git-rhizoid/rhizoid) | Rhizoid - fork, own, and sync git dependencies (rhizoid-cuttings) instead of relying on a package manager. | tool | built with argenv, built with schema-from-types |
| [rhizoid-log](https://github.com/git-rhizoid/git-rhizoid.github.io) | Design log and progress for the Rhizoid project - decisions, concepts, and backlog, kept the tad way. | knowledge base |  |
