# How agents work

The ways, roles and hooks our AI agents follow, and the principles our code is held to. [The whole web](README.md). [What the links mean](README.md#what-the-links-mean).

![How agents work and what it is tied to](pictures/group-agents.svg)

| Thing | What it is for | Sort | Closer |
| --- | --- | --- | --- |
| [agent-access-oco](https://github.com/creation-guidelines/agent-access-oco) | Agent access: every tool usable by agents - two doors, a terminal driver, scenes run as evidence, offered over MCP | idea | [its ties](thing-agent-access-oco.md) |
| [ideal-agent](https://github.com/grenudi/ideal-agent) | The ideal agent: the general practices, skills, hooks and roles of agents in the open commons - an open, transparent database and one Claude Code plugin | bundle | [its ties](thing-ideal-agent.md) |
| [ideal-project-playbook](https://github.com/creation-guidelines/ideal-project-playbook) | How to run any software project to an ideal of clarity and elegance with an agent: the idea, the loop, the guards, the automation. Text-as-data, reStructuredText. | rules, paused | [its ties](thing-ideal-project-playbook.md) |
| [lab-agent](https://github.com/creation-guidelines/lab-agent) | A pull-based agent for a lab machine: runs the scripts it finds in a git repository, one at a time, and reports progress back through git. Outbound connections only. | tool, retired | [its ties](thing-lab-agent.md) |
| [land](https://github.com/grenudi/ideal-agent/tree/HEAD/src/land.rs) | Brings a branch to main: runs every check, refuses when one fails, merges, and reads main back | tool | [its ties](thing-land.md) |
| [one-overview](https://github.com/grenudi/one-overview) | Everything we make, on one map: what each project and tool is for, where it lives, and what it stands on | knowledge base | [its ties](thing-one-overview.md) |
| [software-engineering-canon](https://github.com/creation-guidelines/software-engineering-canon) | Curated canon of software design principles, type-driven techniques and architectures, as an open SQL-queryable dataset. | rules | [its ties](thing-software-engineering-canon.md) |

These lie here too:

| Thing | What it is for | Sort | Closer |
| --- | --- | --- | --- |
| [ikb](https://github.com/grenudi/ideal-knowledge-base/tree/HEAD/ikb) | Record into a knowledge base by domain commands read from its own records/\*.sql: one man page is all an agent needs | tool | [its ties](thing-ikb.md) |
| [rust-ide-one](https://github.com/grenudi/rust-ide-one) | One composed Rust IDE for people and agents: Zed (through our rhizcut), rust-analyzer and the bridges, declared once | bundle | [its ties](thing-rust-ide-one.md) |

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)
