<!-- Written by `ikb compose` from the rows: change those, not this page. -->

# Editing Rust

One Rust editor for people and agents, and an editor core that works on the program's tree. [The whole map](../../../OVERVIEW.md)

```mermaid
flowchart LR
  subgraph this["Editing Rust"]
    rust_analyzer[("rust-analyzer")]
    rust_ide_one["rust-ide-one"]
    rust_lowering_chains_lensed["rust-lowering-chains-lensed"]
    zed[("zed")]
  end
  rust_ide_one ==>|ships| zed
  rust_lowering_chains_lensed --> rust_analyzer
  argenv["argenv"]
  conveyor["conveyor"]
  ideal_knowledge_base["ideal-knowledge-base"]
  rust_ide_one --> argenv
  rust_ide_one -.->|calls the workflows of| conveyor
  this --o|follows by 2| ideal_knowledge_base
```

A plain arrow reads "is built with". A box is a program, a library or a package; a drum is a place, such as a repository; a rounded box is a rule or an idea; a slanted box is a study. An arrow from the whole frame counts how many things in it use what it points to.

| Thing | What it is for | Sort | Uses |
|---|---|---|---|
| [rust-analyzer](https://github.com/grenudi/rust-analyzer) | A Rust compiler front-end for IDEs | fork of [rust-lang/rust-analyzer](https://github.com/rust-lang/rust-analyzer) |  |
| [rust-ide-one](https://github.com/grenudi/rust-ide-one) | One composed Rust IDE for people and agents: Zed (through our rhizcut), rust-analyzer and the bridges, declared once | bundle | built with argenv, calls the workflows of conveyor, ships zed, follows ideal-knowledge-base |
| [rust-lowering-chains-lensed](https://github.com/grenudi/rust-lowering-chains-lensed) | The lens editor core: a Rust crate whose document is rust-analyzer's lossless tree, not a text buffer | library | built with rust-analyzer, follows ideal-knowledge-base |
| [zed](https://github.com/grenudi/zed) | Code at the speed of thought – Zed is a high-performance, multiplayer code editor from the creators of Atom and Tree-sitter. | fork of [zed-industries/zed](https://github.com/zed-industries/zed) |  |
