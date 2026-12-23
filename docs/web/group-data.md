# Data and knowledge

A database made of text files, and the way a project's knowledge is kept in it. [The whole web](README.md). [What the links mean](README.md#what-the-links-mean).

![Data and knowledge and what it is tied to](pictures/group-data.svg)

| Thing | What it is for | Sort | Closer |
| --- | --- | --- | --- |
| [ideal-knowledge-base](https://github.com/grenudi/ideal-knowledge-base) | The ideal knowledge base: how a base is organised so an agent answers by one query - a layer on tad (an open, transparent database), pinned by release | bundle | [its ties](thing-ideal-knowledge-base.md) |
| [ikb](https://github.com/grenudi/ideal-knowledge-base/tree/HEAD/ikb) | Record into a knowledge base by domain commands read from its own records/\*.sql: one man page is all an agent needs | tool | [its ties](thing-ikb.md) |
| [tad](https://github.com/creation-guidelines/tad-engine) | tad: an open, transparent, easily accessible database - text files in git, tables declared as data, every row checked | tool | [its ties](thing-tad.md) |
| [tad-dbgate](https://github.com/grenudi/tad-dbgate) | Open any tad base in DbGate: findings, a pinned local DbGate setup and the guide; kept outside tad | study | [its ties](thing-tad-dbgate.md) |

These lie here too:

| Thing | What it is for | Sort | Closer |
| --- | --- | --- | --- |
| [schema-from-types](https://github.com/grenudi/schema-from-types) | A data file's JSON Schema generated from the Rust types that write it, held fresh by one test, named on the file's first line at the producer's tag | library | [its ties](thing-schema-from-types.md) |

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)
