//! The overview's own tables, as tad keeps them: one JSON object per line, one file per table (declared in tables.toml).

use std::path::Path;

use anyhow::{Context, Result};
use jiff::civil::Date;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::now::State;

#[derive(Deserialize, Clone, Debug)]
pub struct Thing {
    pub id: String,
    pub repo: String,
    pub path: Option<String>,
    pub line: Option<String>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Resting {
    pub repo: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Account {
    pub id: String,
}

/// What a home says of its thing.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct SeenThing {
    pub thing: String,
    pub line: Option<String>,
    pub fork_of: Option<String>,
    pub site: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct SeenResting {
    pub repo: String,
    pub line: Option<String>,
    pub fork_of: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Relation {
    BuiltWith,
    Runs,
    CallsWorkflows,
    Ships,
    Follows,
    ReleasedWith,
    Knows,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct SeenRelation {
    pub from: String,
    pub kind: Relation,
    pub to: String,
    pub read_from: String,
}

/// Everything read from the homes, each list in the order of its table's key.
#[derive(Clone, PartialEq, Eq, Default, Debug)]
pub struct Seen {
    pub things: Vec<SeenThing>,
    pub resting: Vec<SeenResting>,
    pub relations: Vec<SeenRelation>,
}

pub struct Base {
    pub accounts: Vec<Account>,
    pub things: Vec<Thing>,
    pub resting: Vec<Resting>,
    pub seen: Seen,
}

impl Base {
    pub fn read(root: &Path) -> Result<Base> {
        Ok(Base {
            accounts: rows(root, "accounts")?,
            things: rows(root, "things_made")?,
            resting: rows(root, "resting")?,
            seen: Seen {
                things: rows(root, "seen_things")?,
                resting: rows(root, "seen_resting")?,
                relations: rows(root, "seen_relations")?,
            },
        })
    }
}

impl Seen {
    pub fn write(&self, root: &Path, observed: Date) -> Result<()> {
        write_observed(root, "seen_things", &self.things, observed)?;
        write_observed(root, "seen_resting", &self.resting, observed)?;
        write_observed(root, "seen_relations", &self.relations, observed)
    }
}

impl State {
    pub fn write(&self, root: &Path) -> Result<()> {
        write_rows(root, "now_places", &self.places)?;
        write_rows(root, "now_facts", &self.facts)
    }
}

/// A row with the day it was observed, as the seen tables keep it.
#[derive(Serialize)]
struct Observed<'row, Row> {
    #[serde(flatten)]
    row: &'row Row,
    observed: Date,
}

/// A table with no file yet has no rows: tad writes the file with the first one.
fn rows<Row: DeserializeOwned>(root: &Path, table: &str) -> Result<Vec<Row>> {
    let file = root.join("data").join(format!("{table}.json"));
    if !file.exists() {
        return Ok(Vec::new());
    }
    let text = std::fs::read_to_string(&file).with_context(|| format!("{}", file.display()))?;
    text.lines()
        .enumerate()
        .map(|(at, line)| serde_json::from_str(line).with_context(|| format!("{}:{}", file.display(), at + 1)))
        .collect()
}

fn write_observed<Row: Serialize>(root: &Path, table: &str, rows: &[Row], observed: Date) -> Result<()> {
    let rows: Vec<Observed<Row>> = rows.iter().map(|row| Observed { row, observed }).collect();
    write_rows(root, table, &rows)
}

fn write_rows<Row: Serialize>(root: &Path, table: &str, rows: &[Row]) -> Result<()> {
    let lines: Vec<String> = rows.iter().map(serde_json::to_string).collect::<Result<_, _>>()?;
    let file = root.join("data").join(format!("{table}.json"));
    std::fs::write(&file, lines.join("\n") + "\n").with_context(|| format!("{}", file.display()))
}
