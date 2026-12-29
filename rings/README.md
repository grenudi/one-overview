# Rings: our projects and their ties, from the inside out, in a window

What the most stands on is in the middle; each ring outwards uses what is further in. Everything is in view, always: the wheel turns
which ring is large, the wheel over a box grows it, a box the pointer rests on borrows the largest size, a layer goes behind or
off. Who stands beside whom never changes, and no link ever lies on another.

A trial that the author has used and likes. It stands beside the web view (`../web`) and is independent of it: a Cargo workspace with
its own lock file, no part of the program at the root.

    cargo run --release -p rings-window -- orders/real-size.txt

It needs Vulkan or OpenGL, and one of the fonts Noto Sans, DejaVu Sans or Liberation Sans. Keys: `t` times, `d` dark, `h` hover on and off, `a` all sizes
automatic, up and down turn the rings, `q` closes. `--picture OUT.png` draws without a window; the rest is at the head of
`window/src/main.rs`.

| Here | What it is |
|---|---|
| `engine/` | everything that is worked out: places, links, numbers, focus, the scene. No window, no graphics card, no file, no dependency. What goes in and out: the head of `engine/src/lib.rs` |
| `window/` | the program: reads the orders, opens the window, hands the wheel and pointer to the engine, draws its scene with wgpu and shaders of our own |
| `orders/real-size.txt` | what is drawn: our things and ties in three kept orders, for narrow, middling and wide windows. Exported on 2026-12-29 from the web sketch; our own tool that finds an order is still to come, so it does not follow the rows |
| `engine/tests/orders/` | orders and sizes for the tests: ours, forty random ones, and one twice as large |

`make rings` at the root checks it (format, lints, tests); GitHub does so for each change in here. `FPS=1000 JUMPS=2 cargo test
--release -p rings-engine --test gliding -- --nocapture` tells a jump from what is only fast.

Not yet: dragging, zoom, search, the lists of ties. Known: one corner snaps from sharp to round when the wheel turns over a box or a
box is left early; a switched layer takes up to 10 ms a frame at 1920 x 1080, so some are late on a screen of 144 a second.

Why it is so: `tad q row --id 2026-12-29-rings-as-a-native-program` and `tad q row --id rings-native`.
