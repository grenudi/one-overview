<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# Data and knowledge

A database made of text files, and the way a project's knowledge is kept in it. [The whole map](../../../OVERVIEW.md)

```mermaid
flowchart LR
  subgraph this["Data and knowledge"]
    ideal_knowledge_base["ideal-knowledge-base"]
    ikb["ikb"]
    tad["tad"]
    tad_dbgate[/"tad-dbgate"/]
  end
  ideal_knowledge_base -.->|runs| tad
  ikb --> tad
  ikb -.->|runs| tad
  tad_dbgate --o|follows| ideal_knowledge_base
  argenv["argenv"]
  conveyor["conveyor"]
  schema_from_types["schema-from-types"]
  this -->|built with by 2| argenv
  this -.->|calls the workflows of by 2| conveyor
  tad --> schema_from_types
```

A plain arrow reads "is built with". A box is a program, a library or a package; a drum is a place, such as a repository; a rounded box is a rule or an idea; a slanted box is a study. An arrow from the whole frame counts how many things in it use what it points to.

| Thing | What it is for | Sort | Uses |
|---|---|---|---|
| [ideal-knowledge-base](https://github.com/grenudi/ideal-knowledge-base) | The ideal knowledge base: how a base is organised so an agent answers by one query - a layer on tad (an open, transparent database), pinned by release | bundle | runs tad, calls the workflows of conveyor |
| [ikb](https://github.com/grenudi/ideal-knowledge-base/tree/HEAD/ikb) | Record into a knowledge base by domain commands read from its own records/*.sql: one man page is all an agent needs | tool | built with argenv, built with tad, runs tad |
| [tad](https://github.com/creation-guidelines/tad-engine) | tad: an open, transparent, easily accessible database - text files in git, tables declared as data, every row checked | tool | built with argenv, built with schema-from-types, calls the workflows of conveyor |
| [tad-dbgate](https://github.com/grenudi/tad-dbgate) | Open any tad base in DbGate: findings, a pinned local DbGate setup and the guide; kept outside tad | study | follows ideal-knowledge-base |
