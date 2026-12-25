<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# Everything we make

**[Open it to zoom and click](https://grenudi.github.io/one-overview/)**

58 things in 9 groups, as their homes described them on 2026-12-25.

```mermaid
flowchart LR
  phones["<b>Linux on phones</b><br/>osfact, lpoco, lpoco-manifest"]
  desk["<b>Linux on the desk</b><br/>low-latency-arch, lem-arch, snapall"]
  rust["<b>Editing Rust</b><br/>rust-ide-one, rust-analyzer, zed"]
  agents["<b>How agents work</b><br/>land, ideal-agent, software-engineering-canon"]
  git["<b>Git and packages</b><br/>conveyor, rhizoid, rhizoid-log"]
  data["<b>Data and knowledge</b><br/>tad, ideal-knowledge-base, ikb"]
  base["<b>Foundations</b><br/>argenv, schema-from-types"]
  research["<b>Research and ideas</b><br/>one-research, kernel-names-spelled-out, logik-one"]
  others["<b>Work for other projects</b><br/>contributing-jmpsec-osctrl, contributing-kunzisoft-keepassdx, osctrl"]
  agents -->|4| base
  agents -->|5| data
  agents -.->|records 4| data
  agents -->|1| git
  data -->|1| agents
  data -->|3| base
  data -->|3| git
  desk -->|2| base
  desk -->|2| git
  git -->|3| base
  git -->|2| data
  others -->|2| data
  others -.->|records 2| data
  phones -->|4| agents
  phones -->|16| base
  phones -->|5| data
  phones -.->|records 4| data
  phones -->|1| git
  research -->|2| data
  research -.->|records 2| data
  rust -->|1| base
  rust -->|2| data
  rust -.->|records 2| data
  rust -->|1| git
```

A plain arrow says that things in one group are built with things in the other, or run them. A dotted one says only that they keep their records the way ideal-knowledge-base lays down. The number counts how many times. A box names up to three of its things, those with the most ties; all of them are below, and each group's page draws them. [The same as a web](docs/web/README.md), where every link says what it means.

## [Linux on phones](docs/web/group-phones.md)

Mainline Linux brought to phones, one part of the hardware at a time, and the tools that do it.

[device-template](https://github.com/linux-phone-oco/device-template), [google-walleye-lab](https://github.com/linux-phone-oco/google-walleye-lab), [image-install](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/image-install), [image-set](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/image-set), [linux](https://github.com/grenudi/linux), [linux-phone-docs](https://github.com/linux-phone-oco/docs), [lpoco](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/lpoco), [lpoco-attended](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/attended), [lpoco-bringup](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/bringup), [lpoco-ffs-acm](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/ffs-acm), [lpoco-health](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/health), [lpoco-host](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/host), [lpoco-lab](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/devlab), [lpoco-layer](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/layer), [lpoco-lease-petter](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/lease-petter), [lpoco-manifest](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/manifest), [lpoco-root-finder](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/root-finder), [lpoco-tone](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/tone), [osfact](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/osfact), [surya-lab](https://github.com/linux-phone-oco/surya-lab), [text-tidy](https://github.com/linux-phone-oco/lab-tools/tree/HEAD/text-tidy), [sxmo-deviceprofiles](https://github.com/linux-phone-oco/sxmo-deviceprofiles)

## [Linux on the desk](docs/web/group-desk.md)

Programs and Arch packages for a daily Linux machine, made for anybody.

[kmscon](https://github.com/grenudi/kmscon), [lem-arch](https://github.com/grenudi/lem-arch), [low-latency-arch](https://github.com/grenudi/low-latency-arch), [snapall](https://github.com/grenudi/snapall)

## [Editing Rust](docs/web/group-rust.md)

One Rust editor for people and agents, and an editor core that works on the program's tree.

[rust-analyzer](https://github.com/grenudi/rust-analyzer), [rust-ide-one](https://github.com/grenudi/rust-ide-one), [rust-lowering-chains-lensed](https://github.com/grenudi/rust-lowering-chains-lensed), [zed](https://github.com/grenudi/zed)

## [How agents work](docs/web/group-agents.md)

The ways, roles and hooks our AI agents follow, and the principles our code is held to.

[idea-pins](https://github.com/grenudi/ideal-agent/tree/HEAD/crates/idea-pins), [ideal-agent](https://github.com/grenudi/ideal-agent), [land](https://github.com/grenudi/ideal-agent/tree/HEAD/crates/land), [one-overview](https://github.com/grenudi/one-overview), [shell-reader](https://github.com/grenudi/ideal-agent/tree/HEAD/crates/shell-reader), [software-engineering-canon](https://github.com/creation-guidelines/software-engineering-canon), [agent-access-oco](https://github.com/creation-guidelines/agent-access-oco), [ideal-project-playbook](https://github.com/creation-guidelines/ideal-project-playbook), [lab-agent](https://github.com/creation-guidelines/lab-agent)

## [Git and packages](docs/web/group-git.md)

Forks and pins kept in step, and packages built, signed and served.

[arch-repository](https://github.com/grenudi/arch-repository), [conveyor](https://github.com/linux-package-distribution-oco/conveyor), [rhizoid](https://github.com/git-rhizoid/rhizoid), [rhizoid-log](https://github.com/git-rhizoid/git-rhizoid.github.io)

## [Data and knowledge](docs/web/group-data.md)

A database made of text files, and the way a project's knowledge is kept in it.

[ideal-knowledge-base](https://github.com/grenudi/ideal-knowledge-base), [ikb](https://github.com/grenudi/ideal-knowledge-base/tree/HEAD/ikb), [tad](https://github.com/creation-guidelines/tad-engine), [tad-dbgate](https://github.com/grenudi/tad-dbgate)

## [Foundations](docs/web/group-base.md)

Small libraries that many of our programs are built with.

[argenv](https://github.com/argenv-opencommons/argenv), [schema-from-types](https://github.com/grenudi/schema-from-types)

## [Research and ideas](docs/web/group-research.md)

Questions worked on for their own sake, and ideas with no program yet.

[kernel-names-spelled-out](https://github.com/grenudi/kernel-names-spelled-out), [one-research](https://github.com/grenudi/one-research), [essence-oco](https://github.com/creation-guidelines/essence-oco), [logik-one](https://github.com/grenudi/logik-one), [mnemonic-vocabulary-oco](https://github.com/Mnemonic-Vocabulary-org/mnemonic-vocabulary-oco), [rhizome](https://github.com/rhizome-oco/rhizome)

## [Work for other projects](docs/web/group-others.md)

What we found, wrote and sent to projects that are not ours.

[contributing-jmpsec-osctrl](https://github.com/grenudi/contributing-jmpsec-osctrl), [contributing-kunzisoft-keepassdx](https://github.com/grenudi/contributing-kunzisoft-keepassdx), [osctrl](https://github.com/grenudi/osctrl)

## Not worked on now

68 older public repositories are [listed on their own page](docs/composed/resting.md).

