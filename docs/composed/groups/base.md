<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# Foundations

Small libraries that many of our programs are built with. [The whole map](../../../OVERVIEW.md)

```mermaid
flowchart LR
  subgraph this["Foundations"]
    argenv["argenv"]
    schema_from_types["schema-from-types"]
  end
```

A plain arrow reads "is built with". A box is a program, a library or a package; a drum is a place, such as a repository; a rounded box is a rule or an idea; a slanted box is a study.

| Thing | What it is for | Sort | Uses |
|---|---|---|---|
| [argenv](https://github.com/argenv-opencommons/argenv) | Core of the project made in rust to define, produce, test, the model | library |  |
| [schema-from-types](https://github.com/grenudi/schema-from-types) | A data file's JSON Schema generated from the Rust types that write it, held fresh by one test, named on the file's first line at the producer's tag | library |  |
