<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# Linux on the desk

Programs and Arch packages for a daily Linux machine, made for anybody. [The whole map](../../../OVERVIEW.md)

```mermaid
flowchart LR
  subgraph this["Linux on the desk"]
    kmscon[("kmscon")]
    lem_arch["lem-arch"]
    low_latency_arch["low-latency-arch"]
    snapall["snapall"]
  end
  argenv["argenv"]
  conveyor["conveyor"]
  this -->|built with by 2| argenv
  this -.->|calls the workflows of by 2| conveyor
```

A plain arrow reads "is built with". A box is a program, a library or a package; a drum is a place, such as a repository; a rounded box is a rule or an idea; a slanted box is a study. An arrow from the whole frame counts how many things in it use what it points to.

| Thing | What it is for | Sort | Uses |
|---|---|---|---|
| [kmscon](https://github.com/grenudi/kmscon) | Linux KMS/DRM based virtual Console Emulator | fork of [kmscon/kmscon](https://github.com/kmscon/kmscon) |  |
| [lem-arch](https://github.com/grenudi/lem-arch) | Lem, the Common Lisp editor and IDE, and qlot, packaged for Arch Linux and served signed from [grenudi] | packages | calls the workflows of conveyor |
| [low-latency-arch](https://github.com/grenudi/low-latency-arch) | Sound and games first on a loaded CPU: PipeWire and Steam games at the top cgroup weight, scx_lavd in gaming mode, as Arch packages served from [grenudi] | packages | built with argenv, calls the workflows of conveyor |
| [snapall](https://github.com/grenudi/snapall) | Safety net for Linux: snapshot your whole system in one command or a friendly terminal UI (mouse or keyboard), restore files, tidy old snapshots. Try risky things (Arch updates, desktop themes) and go back. Plug-and-play on top of snapper and Btrfs. | tool | built with argenv |
