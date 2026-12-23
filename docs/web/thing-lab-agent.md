# lab-agent

A pull-based agent for a lab machine: runs the scripts it finds in a git repository, one at a time, and reports progress back through git. Outbound connections only.

Home: [lab-agent](https://github.com/creation-guidelines/lab-agent). In: [How agents work](group-agents.md).

![lab-agent with all its ties](pictures/thing-lab-agent.svg)

- lab-agent is built with [argenv](thing-argenv.md)
- lab-agent is built with [tad](thing-tad.md)
- lab-agent calls the workflows of [conveyor](thing-conveyor.md)

[What the links mean](README.md#what-the-links-mean).

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)
