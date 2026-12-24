# conveyor

One packaging conveyor every project calls, not copies: signed Arch and Alpine repositories from one declaration

Home: [conveyor](https://github.com/linux-package-distribution-oco/conveyor). In: [Git and packages](group-git.md).

[How it stands now](https://github.com/grenudi/one-overview/blob/now/now/thing-conveyor.md): what it is doing, what it waits on and what comes next.

![conveyor with all its ties](pictures/thing-conveyor.svg)

- [arch-repository](thing-arch-repository.md) calls the workflows of conveyor
- conveyor is built with [argenv](thing-argenv.md)
- [ideal-knowledge-base](thing-ideal-knowledge-base.md) calls the workflows of conveyor
- [lab-agent](thing-lab-agent.md) calls the workflows of conveyor
- [lem-arch](thing-lem-arch.md) calls the workflows of conveyor
- [low-latency-arch](thing-low-latency-arch.md) calls the workflows of conveyor
- [rust-ide-one](thing-rust-ide-one.md) calls the workflows of conveyor
- [tad](thing-tad.md) calls the workflows of conveyor

[What the links mean](README.md#what-the-links-mean).

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)
