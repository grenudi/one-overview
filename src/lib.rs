//! What the overview's program is made of: the base it reads (`base`), GitHub as it is now (`github`), what the homes say
//! of each thing (`homes`), what a repository graph states (`graphs`), whether the sites they name answer (`sites`), and what
//! the overview misses (`findings`); then what each place is doing now: what its base answers (`bases`), the rows made of it
//! (`now`), and which words of a base may stand on a public page (`public`). Only `base`, `github`, `graphs`, `sites` and
//! `bases` touch the world.

pub mod base;
pub mod bases;
pub mod contract;
pub mod findings;
pub mod github;
pub mod graphs;
pub mod homes;
pub mod now;
pub mod public;
pub mod sites;
pub mod things;
