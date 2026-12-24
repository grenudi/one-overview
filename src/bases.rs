//! What each base answers now: its home is fetched as far as tad needs it, and tad is asked the base's own named queries.
//! Nothing here reads a base's files itself.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::de::DeserializeOwned;

use crate::github::in_parallel;
use crate::now::Answers;

/// What a base is made of, as far as a query needs it.
const PARTS: [&str; 3] = ["tables.toml", "data", "queries"];
/// Where a base stands in a repository: its root, else the folder of this name.
const FOLDER: &str = "knowledge-base";

/// The answers of those of `repos` that hold a base, read under `scratch`, which is left empty.
pub fn answers(repos: &[String], scratch: &Path) -> Result<Vec<Answers>> {
    run(Command::new("tad").arg("--version")).context("tad is needed on PATH")?;
    fs::create_dir_all(scratch).with_context(|| scratch.display().to_string())?;
    let asked = in_parallel(repos, |repo| one(repo, &scratch.join(repo.replace('/', "-"))).with_context(|| repo.clone()));
    fs::remove_dir_all(scratch).with_context(|| scratch.display().to_string())?;
    let answers: Vec<Answers> = asked?.into_iter().flatten().collect();
    if answers.iter().all(|base| base.next.is_none()) {
        bail!("no base answered what is next: tad or its engine does not work here (tad engine installs it)");
    }
    Ok(answers)
}

fn one(repo: &str, into: &Path) -> Result<Option<Answers>> {
    let address = format!("https://github.com/{repo}");
    run(git().args(["clone", "--quiet", "--depth", "1", "--filter=blob:none", "--no-checkout", &address]).arg(into))?;
    let Some((folder, parts)) = base_in(into)? else { return Ok(None) };
    run(git().arg("-C").arg(into).args(["checkout", "--quiet", "HEAD", "--"]).args(&parts))?;
    let at = run(git().arg("-C").arg(into).args(["rev-parse", "--short", "HEAD"]))?.trim().to_owned();
    let base = into.join(folder);
    Ok(Some(Answers {
        repo: repo.to_owned(),
        at,
        next: ask(repo, &base, &["next"]),
        ready: ask(repo, &base, &["ready", "--show", "ready"]),
        waits: ask(repo, &base, &["author-waits"]),
    }))
}

/// The folder of a clone that holds a base, and the paths of its parts.
fn base_in(clone: &Path) -> Result<Option<(&'static str, Vec<String>)>> {
    for folder in ["", FOLDER] {
        let tree = format!("HEAD:{folder}");
        let listed = run(git().arg("-C").arg(clone).args(["ls-tree", "--name-only", &tree]));
        let Ok(listed) = listed else { continue };
        let has = |part: &str| listed.lines().any(|name| name == part);
        if has(PARTS[0]) {
            let parts = PARTS.iter().filter(|part| has(part));
            return Ok(Some((folder, parts.map(|part| Path::new(folder).join(part).display().to_string()).collect())));
        }
    }
    Ok(None)
}

/// A base's answer to one of its queries; nothing, said on the error output, when it does not answer it.
fn ask<Row: DeserializeOwned>(repo: &str, base: &Path, query: &[&str]) -> Option<Vec<Row>> {
    let said = run(without_keys(Command::new("tad")).current_dir(base).arg("q").args(query).args(["--format", "json"]))
        .and_then(|rows| Ok(serde_json::from_str(&rows)?));
    said.inspect_err(|problem| eprintln!("{repo}: does not answer {}: {problem:#}", query[0])).ok()
}

fn git() -> Command {
    let mut command = without_keys(Command::new("git"));
    // A fetched repository's link could lead out of its clone: it is checked out as a plain file.
    command.args(["-c", "core.symlinks=false"]);
    command
}

/// What is fetched and asked here is public: it is given no key of ours.
fn without_keys(mut command: Command) -> Command {
    command.env_remove("GH_TOKEN").env_remove("GITHUB_TOKEN").env("GIT_TERMINAL_PROMPT", "0");
    command
}

fn run(command: &mut Command) -> Result<String> {
    let output = command.output()?;
    if !output.status.success() {
        bail!("{:?}: {}", command, String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(String::from_utf8(output.stdout)?)
}
