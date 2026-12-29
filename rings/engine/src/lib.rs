//! A dependency graph in rings: from a kept order and sizes to places and ways, and from the reader's hand to what is drawn.
//! No window, no graphics card, no file, no clock: every moment comes in as a number of milliseconds.
//!
//! It has two floors, and a program can stand on either.
//!
//! **The picture** (`order`, `place`, `calm`, `carve`): an [`order::Order`] says who stands beside whom, and never changes; a
//! [`place::Look`] says how large each ring, box and layer is. [`place::ring_fit`] gives a picture at rest, [`place::ring_between`] one on
//! the way between two; [`end::links`] bends the links and cuts their numbers in. Nothing here knows of a reader. [`check`] asks a picture
//! whether the rules hold: no link on another, none on a box or a number, the order kept.
//!
//! **The rings that follow a hand** (`rows`, `focus`, `end`, `frame`, `scene`), on top of it:
//!
//! | in | |
//! |---|---|
//! | [`rows::Rows`] | the things' names, their layers, and one or more kept orders |
//! | [`focus::Event`] and the moment | wheel, pointer, a layer switched, the room's size, and what was drawn last |
//!
//! | out | |
//! |---|---|
//! | [`focus::Focus::wake`] | when it wants to be asked again: at the next frame, at a moment, or never |
//! | [`focus::Focus::wanted`] | the end picture it waits for; [`end::Ends`] makes it, on whatever thread the program likes |
//! | [`scene::Scene`] | what to draw, from the back to the front, in pixels, a colour named by what it is for |
//!
//! Whoever draws brings colours, letters and a window. The other modules are how the picture is worked out; they are open for the tests.
//! The feature `clock` alone reads the time, to say which part takes how long; it is off.

pub mod bends;
pub mod calm;
pub mod carve;
pub mod check;
pub mod clock;
pub mod direct;
pub mod end;
pub mod focus;
pub mod frame;
pub mod join;
pub mod lanes;
pub mod marks;
pub mod mix;
pub mod order;
pub mod place;
pub mod rows;
pub mod scene;
pub mod sizes;
pub mod slant;
pub mod turns;
