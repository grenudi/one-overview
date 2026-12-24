//! What a repository graph states, asked of rhizoid, whose format it is: `rhizoid check --graph FILE --json` reads one with
//! no clone and no network. The answer's shape is https://github.com/git-rhizoid/rhizoid, schema/rhizoid.edges.schema.json.

use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// The file a repository keeps its graph in.
pub const GRAPH: &str = "rhizoid.graph.toml";

/// One edge: what follows a source, and where each follower pins it. Names are not unique: one tool may have an edge for
/// each of its followers.
#[derive(Deserialize, Clone, Debug)]
pub struct Edge {
    pub kind: String,
    pub name: String,
    pub source: Option<String>,
    #[serde(default)]
    pub followers: Vec<String>,
    pub pin: Option<Pin>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Pin {
    pub file: String,
    /// The place in a TOML file that holds the version; a pin that is a line of a file has none.
    pub key: Option<String>,
}

#[derive(Deserialize)]
struct Answer {
    edges: Vec<Edge>,
}

pub fn parse(answer: &str) -> Result<Vec<Edge>> {
    Ok(serde_json::from_str::<Answer>(answer).context("rhizoid's answer is not the edges its schema declares")?.edges)
}

/// The edges of a graph, given as text. name: whose it is, so that two read at once do not share a file.
pub fn edges(name: &str, graph: &str) -> Result<Vec<Edge>> {
    let file = std::env::temp_dir().join(format!("overview-{}-{}.toml", std::process::id(), name.replace('/', "-")));
    std::fs::write(&file, graph).with_context(|| format!("{}", file.display()))?;
    let output = Command::new("rhizoid").args(["check", "--json", "--graph"]).arg(&file).output();
    std::fs::remove_file(&file).with_context(|| format!("{}", file.display()))?;
    let output = output.context("rhizoid is needed on PATH")?;
    if !output.status.success() {
        bail!("rhizoid check: {}", String::from_utf8_lossy(&output.stderr).trim());
    }
    parse(&String::from_utf8(output.stdout)?)
}
