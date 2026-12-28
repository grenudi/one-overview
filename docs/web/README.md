# The web of everything we make

**[Open it to zoom and click, and to choose how it is laid out](https://grenudi.github.io/one-overview/)**

[What each place is doing now, and what waits and on whom](https://github.com/grenudi/one-overview/blob/now/now/README.md), read every few hours; in the page to click it is the button Now.

**[Come nearer to a thing, and it says more](https://grenudi.github.io/one-overview/near/)**: the same things and links on Continuous UI, for a finger, a mouse or a hand.

![Our groups, and how the things in them are tied](pictures/groups.svg)

Each arrow says how things in one group use things in the other, and how many times. Closer: a page for each group below, and [everything in one picture](pictures/everything.svg).

**[Linux on phones](group-phones.md)**. Mainline Linux brought to phones, one part of the hardware at a time, and the tools that do it. [device-template](thing-device-template.md), [google-walleye-lab](thing-google-walleye-lab.md), [image-install](thing-image-install.md), [image-set](thing-image-set.md), [linux](thing-linux.md), [linux-phone-docs](thing-linux-phone-docs.md), [lpoco](thing-lpoco.md), [lpoco-attended](thing-lpoco-attended.md), [lpoco-bringup](thing-lpoco-bringup.md), [lpoco-ffs-acm](thing-lpoco-ffs-acm.md), [lpoco-health](thing-lpoco-health.md), [lpoco-host](thing-lpoco-host.md), [lpoco-lab](thing-lpoco-lab.md), [lpoco-layer](thing-lpoco-layer.md), [lpoco-lease-petter](thing-lpoco-lease-petter.md), [lpoco-manifest](thing-lpoco-manifest.md), [lpoco-root-finder](thing-lpoco-root-finder.md), [lpoco-tone](thing-lpoco-tone.md), [osfact](thing-osfact.md), [surya-lab](thing-surya-lab.md), [sxmo-deviceprofiles](thing-sxmo-deviceprofiles.md), [text-tidy](thing-text-tidy.md).

**[Linux on the desk](group-desk.md)**. Programs and Arch packages for a daily Linux machine, made for anybody. [kmscon](thing-kmscon.md), [lem-arch](thing-lem-arch.md), [low-latency-arch](thing-low-latency-arch.md), [snapall](thing-snapall.md).

**[Editing Rust](group-rust.md)**. One Rust editor for people and agents, and an editor core that works on the program's tree. [rust-analyzer](thing-rust-analyzer.md), [rust-ide-one](thing-rust-ide-one.md), [rust-lowering-chains-lensed](thing-rust-lowering-chains-lensed.md), [zed](thing-zed.md).

**[How agents work](group-agents.md)**. The ways, roles and hooks our AI agents follow, and the principles our code is held to. [agent-access-oco](thing-agent-access-oco.md), [idea-pins](thing-idea-pins.md), [ideal-agent](thing-ideal-agent.md), [ideal-project-playbook](thing-ideal-project-playbook.md), [lab-agent](thing-lab-agent.md), [land](thing-land.md), [one-overview](thing-one-overview.md), [shell-reader](thing-shell-reader.md), [software-engineering-canon](thing-software-engineering-canon.md).

**[Git and packages](group-git.md)**. Forks and pins kept in step, and packages built, signed and served. [arch-repository](thing-arch-repository.md), [conveyor](thing-conveyor.md), [rhizoid](thing-rhizoid.md), [rhizoid-log](thing-rhizoid-log.md).

**[Data and knowledge](group-data.md)**. A database made of text files, and the way a project's knowledge is kept in it. [ideal-knowledge-base](thing-ideal-knowledge-base.md), [ikb](thing-ikb.md), [tad](thing-tad.md), [tad-dbgate](thing-tad-dbgate.md).

**[Foundations](group-base.md)**. Small libraries that many of our programs are built with. [argenv](thing-argenv.md), [schema-from-types](thing-schema-from-types.md).

**[Research and ideas](group-research.md)**. Questions worked on for their own sake, and ideas with no program yet. [essence-oco](thing-essence-oco.md), [kernel-names-spelled-out](thing-kernel-names-spelled-out.md), [logik-one](thing-logik-one.md), [mnemonic-vocabulary-oco](thing-mnemonic-vocabulary-oco.md), [one-research](thing-one-research.md), [rhizome](thing-rhizome.md).

**[Work for other projects](group-others.md)**. What we found, wrote and sent to projects that are not ours. [contributing-jmpsec-osctrl](thing-contributing-jmpsec-osctrl.md), [contributing-kunzisoft-keepassdx](thing-contributing-kunzisoft-keepassdx.md), [osctrl](thing-osctrl.md).

## What our principles say of it

[What the principles of our canon find in these ties](judgements.md), with the reasons.

## What the links mean

| A link says | It means |
| --- | --- |
| is built with | Its code is compiled with the other: a dependency in its Cargo.toml, or the crate it is a part of. |
| builds | It makes the other from its source, for its own use. |
| runs | It starts the other's program while it works. |
| calls the workflows of | Its releases are made and served by the other's GitHub workflows. |
| ships | It carries the other to whoever uses it: in its package, its release, its repository or its image. |
| keeps its records by | It holds a knowledge base laid out by the other, at a pinned release. |
| is released with | They get one version, that of the whole group: a change in either gives both a new release. |
| knows | It names the other in its code or in a list it keeps, though it does not need it: a change there can surprise it. |

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)
