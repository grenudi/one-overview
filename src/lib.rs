//! What the overview's program is made of: the base it reads (`base`), GitHub as it is now (`github`), what the homes say
//! of each thing (`homes`), whether the sites they name answer (`sites`), and what the overview misses (`findings`). Only
//! `base`, `github` and `sites` touch the world.

pub mod base;
pub mod contract;
pub mod findings;
pub mod github;
pub mod homes;
pub mod sites;
