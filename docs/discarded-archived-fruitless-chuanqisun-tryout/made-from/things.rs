// discarded-archived-fruitless-chuanqisun-tryout: tried and found of no use for us; view only, do not change, fix or build on it
//! The rows the page on Continuous UI reads (`docs/near/things.json`), as Racket writes them
//! (`web/renders/continuous.rkt`): the shape is declared here, its schema is made from it, and a test holds the file to both.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Everything we make, as a page that lays it out itself needs it.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Things {
    /// The schema the file names; a checker may read the rows without this line.
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    /// The address of how each place stands now.
    pub now: String,
    /// The room all cards take, across and down.
    pub world: (u32, u32),
    /// The room of one card.
    pub cell: (u32, u32),
    /// The thing with the most ties.
    pub centre: String,
    /// The most tied thing of each group.
    pub tour: Vec<String>,
    pub counts: Vec<Count>,
    pub groups: Vec<Group>,
    pub kinds: Vec<Kind>,
    pub things: Vec<Thing>,
    /// From a thing, to a thing, and which of `kinds` it is.
    pub ties: Vec<(String, String, usize)>,
}

/// What is counted of a thing.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Count {
    pub sym: String,
    pub code: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Group {
    pub id: String,
    pub title: String,
    pub x: f64,
    pub y: f64,
}

/// A kind of tie: its word, and what it means.
#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    pub says: String,
    pub means: String,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    pub id: String,
    pub name: String,
    pub line: String,
    pub sort: String,
    pub nature: String,
    pub note: String,
    /// Which of `groups` is its own.
    pub group: usize,
    /// The titles of the other groups it is in.
    pub also: Vec<String>,
    pub x: f64,
    pub y: f64,
    /// One number for each of `counts`, in their order.
    pub counts: Vec<u32>,
    /// Where it lives; none for what has no home yet.
    pub home: Option<String>,
    pub site: String,
    /// Its own page here.
    pub page: String,
}

#[cfg(test)]
mod tests {
    use super::Things;

    #[test]
    fn the_schema_is_fresh() {
        schema_from_types::hold::<Things>("schema/things.schema.json");
    }

    #[test]
    fn the_page_reads_rows_of_this_shape() {
        let rows: Things = serde_json::from_str(include_str!("../docs/near/things.json"))
            .expect("docs/near/things.json is of the declared shape");
        assert!(rows.things.iter().all(|t| t.group < rows.groups.len() && t.counts.len() == rows.counts.len()));
        assert!(rows.ties.iter().all(|(_, _, kind)| *kind < rows.kinds.len()));
    }
}
