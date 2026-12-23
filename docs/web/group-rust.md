# Editing Rust

One Rust editor for people and agents, and an editor core that works on the program's tree. [The whole web](README.md). [What the links mean](README.md#what-the-links-mean).

![Editing Rust and what it is tied to](pictures/group-rust.svg)

| Thing | What it is for | Sort | Closer |
| --- | --- | --- | --- |
| [rust-analyzer](https://github.com/grenudi/rust-analyzer) | A Rust compiler front-end for IDEs | fork | [its ties](thing-rust-analyzer.md) |
| [rust-ide-one](https://github.com/grenudi/rust-ide-one) | One composed Rust IDE for people and agents: Zed (through our rhizcut), rust-analyzer and the bridges, declared once | bundle | [its ties](thing-rust-ide-one.md) |
| [rust-lowering-chains-lensed](https://github.com/grenudi/rust-lowering-chains-lensed) | The lens editor core: a Rust crate whose document is rust-analyzer's lossless tree, not a text buffer | library | [its ties](thing-rust-lowering-chains-lensed.md) |
| [zed](https://github.com/grenudi/zed) | Code at the speed of thought – Zed is a high-performance, multiplayer code editor from the creators of Atom and Tree-sitter. | fork | [its ties](thing-zed.md) |

Made from the rows by `make web-pages`; change those, not this page. [How it works](../../DESIGN.md)
