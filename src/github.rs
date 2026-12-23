//! GitHub as it is now, asked through `gh`. Only public repositories are ever read: this map is public, and its check's
//! output is too.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::base::Base;

/// How many repositories are read at once.
const READERS: usize = 8;

#[derive(Deserialize, Clone, Debug)]
pub struct Repository {
    pub full_name: String,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub fork: bool,
    pub archived: bool,
    pub private: bool,
}

/// What a repository holds that says something of its things.
#[derive(Clone, Default, Debug)]
pub struct Home {
    pub files: BTreeSet<String>,
    /// The files `homes` reads, by path.
    pub texts: BTreeMap<String, String>,
    pub fork_of: Option<String>,
}

#[derive(Default)]
pub struct World {
    /// Every public repository of the accounts, by full name.
    pub repositories: BTreeMap<String, Repository>,
    /// The homes of the things on the overview, and the parents of the resting forks.
    pub homes: BTreeMap<String, Home>,
}

pub fn read_world(base: &Base) -> Result<World> {
    let mut repositories = BTreeMap::new();
    for account in &base.accounts {
        for repository in public_repositories(&account.id)? {
            repositories.insert(repository.full_name.clone(), repository);
        }
    }
    let drawn: BTreeSet<&str> = base.things.iter().map(|thing| thing.repo.as_str()).collect();
    let resting = base.resting.iter().map(|row| row.repo.as_str());
    let wanted: BTreeSet<&str> = drawn.iter().copied().chain(resting).collect();
    let to_read: Vec<&Repository> = wanted.iter().filter_map(|name| repositories.get(*name)).collect();
    let homes = in_parallel(&to_read, |repository| {
        let home =
            read_home(repository, drawn.contains(repository.full_name.as_str())).with_context(|| repository.full_name.clone())?;
        Ok((repository.full_name.clone(), home))
    })?;
    Ok(World { repositories, homes: homes.into_iter().collect() })
}

/// A fork's files are its upstream's, so only its parent is asked; a resting repository's files are not read at all.
fn read_home(repository: &Repository, drawn: bool) -> Result<Home> {
    let name = &repository.full_name;
    if repository.fork {
        let parent = gh(&[&format!("repos/{name}"), "--jq", ".parent.full_name"])?;
        return Ok(Home { fork_of: Some(parent.trim().to_owned()), ..Home::default() });
    }
    if !drawn {
        return Ok(Home::default());
    }
    let files: BTreeSet<String> =
        gh(&[&format!("repos/{name}/git/trees/HEAD?recursive=1"), "--jq", ".tree[]|select(.type==\"blob\")|.path"])?
            .lines()
            .map(str::to_owned)
            .collect();
    let texts = files
        .iter()
        .filter(|path| says_something(path))
        .map(|path| {
            let text = gh(&["-H", "Accept: application/vnd.github.raw", &format!("repos/{name}/contents/{path}")])?;
            Ok((path.clone(), text))
        })
        .collect::<Result<_>>()?;
    Ok(Home { files, texts, fork_of: None })
}

/// The files whose declared formats `homes` knows. A crate kept as research or as a test's fixture is not ours to list.
fn says_something(path: &str) -> bool {
    let aside = ["research/", "tests/", "fixtures/"].iter().any(|dir| path.starts_with(dir) || path.contains(&format!("/{dir}")));
    let manifest = (path == "Cargo.toml" || path.ends_with("/Cargo.toml")) && !aside;
    let workflow = path.starts_with(".github/workflows/") && (path.ends_with(".yml") || path.ends_with(".yaml"));
    manifest || workflow || path == "idealkb.toml" || path == "packaging/conveyor.toml"
}

fn public_repositories(account: &str) -> Result<Vec<Repository>> {
    let lines = gh(&[
        "--paginate",
        &format!("users/{account}/repos?type=public&per_page=100"),
        "--jq",
        ".[]|{full_name,description,homepage,fork,archived,private}",
    ])?;
    let all: Vec<Repository> =
        lines.lines().map(serde_json::from_str).collect::<Result<_, _>>().with_context(|| account.to_owned())?;
    Ok(all.into_iter().filter(|repository| !repository.private).collect())
}

fn gh(arguments: &[&str]) -> Result<String> {
    let output = Command::new("gh").arg("api").args(arguments).output().context("gh, GitHub's command, is needed")?;
    if !output.status.success() {
        bail!("gh api {}: {}", arguments.join(" "), String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(String::from_utf8(output.stdout)?)
}

pub(crate) fn in_parallel<Item: Sync, Done: Send>(
    items: &[Item],
    work: impl Fn(&Item) -> Result<Done> + Sync,
) -> Result<Vec<Done>> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::with_capacity(items.len()));
    std::thread::scope(|scope| {
        for _ in 0..READERS {
            scope.spawn(|| {
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let result = work(item);
                    done.lock().expect("no reader panics while it holds the list").push(result);
                }
            });
        }
    });
    done.into_inner().expect("no reader panics while it holds the list").into_iter().collect()
}
