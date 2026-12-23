# Who should put the pages together (2026-12-23)

The author's question: facts in our tables, and a real language to compose pages from them; Racket seems the best so far. The
same group page was made in each way that could be tried. All read the same rows by the same queries.

| | SQL and `ikb compose` (today) | Racket | Rust with askama | Typst | Pollen |
|---|---|---|---|---|---|
| tried here | yes, on main | yes, `web/` | yes, `askama/` | read only | read only |
| a repeated piece | copied into each query | a function | an included file, or a method | a function | a function (it is Racket) |
| a section made of sections | string joining | a function | templates in templates | yes | yes |
| a misspelled field | stops | stops when compiled | stops when compiled | - | - |
| a missing fact | an empty cell, unless the query says otherwise | stops, by the piece's own check | stops, by the type | - | - |
| a link that leads nowhere | not seen | stops, by our check | we would write the same check | HTML only | we would write it |
| GitHub Markdown | yes | yes | yes | no | yes, through its preprocessor |
| HTML | no | yes | yes | "do not use in production", its own manual says | yes |
| pictures from the rows | Mermaid only: no overlapping circles | our own SVG | our own SVG, by the same work | SVG of a page it lays out | our own |
| prose with holes in it | poor: quoted strings | very good: text first | good: text files | very good | very good |
| a word changed, seen again | at once | 0.6 s to compile | 1.0 s to compile | - | - |
| to install | nothing new | 36 MB to fetch (racket-minimal from Racket's site), 194 MB for Arch's full package | nothing new | 16 MB | Racket and a package |

What was found on the way:

- The broken Markdown was Scribble's own Markdown renderer only. `scribble/text` and the same `@` notation in plain Racket write
  Markdown and Mermaid untouched. Pictures as SVG need no Mermaid at all.
- Stock Scribble to HTML (`scribble-html/overview.scrbl`) reads the same rows in 1.1 s and looks like Racket's manual. It writes
  seven files, 0.6 MB, most of it fonts. A link to a section that is not there gave a warning and exit 0. The manual look is
  made for programs' documentation, and GitHub does not show HTML files. So the short door stays Markdown.
- What an agent must learn to change a page: that `@name[argument]{text}` calls a function inside text, and `web/documents/`.
  To add a picture: also `web/views` and `web/layout`. The code and its tests were written in one sitting by an agent.
