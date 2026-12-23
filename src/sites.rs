//! Whether the sites our things name answer, asked through `curl`.

use std::collections::BTreeSet;
use std::process::{Command, Stdio};

use anyhow::{Context, Result};

use crate::base::Seen;
use crate::github::in_parallel;

/// The sites that give no page, each asked a few times over some seconds, so that one lost answer is not a dead site.
pub fn silent(seen: &Seen) -> Result<BTreeSet<String>> {
    let sites: Vec<&String> = seen.things.iter().filter_map(|thing| thing.site.as_ref()).collect();
    let answers = in_parallel(&sites, |site| Ok((site.to_string(), answers(site)?)))?;
    Ok(answers.into_iter().filter(|(_, answers)| !answers).map(|(site, _)| site).collect())
}

fn answers(site: &str) -> Result<bool> {
    let status = Command::new("curl")
        .args(["--fail", "--silent", "--location", "--max-time", "20", "--retry", "3", "--retry-all-errors"])
        .args(["--output", "/dev/null", "--", site])
        .stderr(Stdio::null())
        .status()
        .context("curl is needed")?;
    Ok(status.success())
}
