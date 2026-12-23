<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# How agents work

The ways, roles and hooks our AI agents follow, and the principles our code is held to. [The whole map](../../../OVERVIEW.md)

```mermaid
flowchart LR
  subgraph this["How agents work"]
    agent_access_oco(["agent-access-oco"])
    ideal_agent["ideal-agent"]
    ideal_project_playbook(["ideal-project-playbook"])
    lab_agent["lab-agent"]
    land["land"]
    one_overview[("one-overview")]
    software_engineering_canon(["software-engineering-canon"])
  end
  ideal_agent ==>|ships| land
  argenv["argenv"]
  conveyor["conveyor"]
  ideal_knowledge_base["ideal-knowledge-base"]
  tad["tad"]
  this -->|built with by 3| argenv
  lab_agent -.->|calls the workflows of| conveyor
  this --o|follows by 4| ideal_knowledge_base
  lab_agent --> tad
```

A plain arrow reads "is built with". A box is a program, a library or a package; a drum is a place, such as a repository; a rounded box is a rule or an idea; a slanted box is a study. An arrow from the whole frame counts how many things in it use what it points to.

| Thing | What it is for | Sort | Uses |
|---|---|---|---|
| [ideal-agent](https://github.com/grenudi/ideal-agent) | The ideal agent: the general practices, skills, hooks and roles of agents in the open commons - an open, transparent database and one Claude Code plugin | bundle | built with argenv, ships land, follows ideal-knowledge-base |
| [land](https://github.com/grenudi/ideal-agent/tree/HEAD/src/land.rs) | Brings a branch to main: runs every check, refuses when one fails, merges, and reads main back | tool |  |
| [one-overview](https://github.com/grenudi/one-overview) | Everything we make, on one map: what each project and tool is for, where it lives, and what it stands on | knowledge base | built with argenv, follows ideal-knowledge-base |
| [software-engineering-canon](https://github.com/creation-guidelines/software-engineering-canon) | Curated canon of software design principles, type-driven techniques and architectures, as an open SQL-queryable dataset. | rules | follows ideal-knowledge-base |
| [agent-access-oco](https://github.com/creation-guidelines/agent-access-oco) | Agent access: every tool usable by agents - two doors, a terminal driver, scenes run as evidence, offered over MCP | idea |  |
| [ideal-project-playbook](https://github.com/creation-guidelines/ideal-project-playbook) | How to run any software project to an ideal of clarity and elegance with an agent: the idea, the loop, the guards, the automation. Text-as-data, reStructuredText. | rules, paused | follows ideal-knowledge-base |
| [lab-agent](https://github.com/creation-guidelines/lab-agent) | A pull-based agent for a lab machine: runs the scripts it finds in a git repository, one at a time, and reports progress back through git. Outbound connections only. | tool, retired | built with argenv, built with tad, calls the workflows of conveyor |
