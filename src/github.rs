//! GitHub as it is now, asked through `gh`. Only public repositories are ever read: this map is public, and its check's
//! output is too.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Context, Result, bail};
use jiff::Timestamp;
use serde::Deserialize;

use crate::base::{Account, Base, Thing};
use crate::graphs::{self, Edge, GRAPH};
use crate::now::{Landed, Landing};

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
    /// What its repository graph states, when it keeps one.
    pub edges: Vec<Edge>,
    pub fork_of: Option<String>,
}

#[derive(Default)]
pub struct World {
    /// Every public repository of the accounts, by full name.
    pub repositories: BTreeMap<String, Repository>,
    /// The homes of the things on the overview, and the parents of the resting forks.
    pub homes: BTreeMap<String, Home>,
}

/// Every public repository of the accounts, by full name.
pub fn public(accounts: &[Account]) -> Result<BTreeMap<String, Repository>> {
    let mut repositories = BTreeMap::new();
    for account in accounts {
        for repository in public_repositories(&account.id)? {
            repositories.insert(repository.full_name.clone(), repository);
        }
    }
    Ok(repositories)
}

/// The repositories that may hold a base of ours: each public home of a thing that is not a fork, once.
pub fn own_homes(things: &[Thing], public: &BTreeMap<String, Repository>) -> Vec<String> {
    let homes = things.iter().filter(|thing| public.get(&thing.repo).is_some_and(|repository| !repository.fork));
    homes.map(|thing| thing.repo.clone()).collect::<BTreeSet<_>>().into_iter().collect()
}

/// What landed in each thing's home since a moment, the latest first. A thing whose home is not among the public
/// repositories has no entry.
pub fn landed(things: &[Thing], public: &BTreeMap<String, Repository>, since: Timestamp) -> Result<BTreeMap<String, Landed>> {
    let listed: Vec<(&Thing, &Repository)> = things.iter().filter_map(|thing| Some((thing, public.get(&thing.repo)?))).collect();
    let read = in_parallel(&listed, |(thing, repository)| {
        let landed = if repository.fork {
            Landed::Fork
        } else {
            Landed::Since(commits(&repository.full_name, thing.path.as_deref(), since).with_context(|| thing.id.clone())?)
        };
        Ok((thing.id.clone(), landed))
    })?;
    Ok(read.into_iter().collect())
}

/// The commits of a repository's default branch since a moment, of one path in it when given.
fn commits(repo: &str, path: Option<&str>, since: Timestamp) -> Result<Vec<Landing>> {
    let of_path = path.map(|path| format!("&path={path}")).unwrap_or_default();
    let lines = gh(&[
        "--paginate",
        &format!("repos/{repo}/commits?since={since}&per_page=100{of_path}"),
        "--jq",
        r#".[]|{at:.commit.committer.date,subject:(.commit.message|split("\n")[0])}"#,
    ])?;
    lines.lines().map(serde_json::from_str).collect::<Result<_, _>>().with_context(|| repo.to_owned())
}

pub fn read_world(base: &Base) -> Result<World> {
    let repositories = public(&base.accounts)?;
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
    let read = |path: &str| gh(&["-H", "Accept: application/vnd.github.raw", &format!("repos/{name}/contents/{path}")]);
    let texts =
        files.iter().filter(|path| says_something(path)).map(|path| Ok((path.clone(), read(path)?))).collect::<Result<_>>()?;
    let edges = if files.contains(GRAPH) { graphs::edges(name, &read(GRAPH)?)? } else { Vec::new() };
    Ok(Home { files, texts, edges, fork_of: None })
}

/// The files read at a repository's root: what a base follows (its records, a phone's device layer), which packages a
/// repository serves, which programs are released as one, which its checks install, and of a source, what it lays in its
/// bases and who they are.
const AT_THE_ROOT: [&str; 7] =
    ["idealkb.toml", "devicebase.toml", "packaging/conveyor.toml", "release-plz.toml", "Makefile", "generic", "consumers"];

/// Whether this is a script that installs one program at a pinned release, by the name all our homes give it.
pub fn installs(path: &str) -> bool {
    path.rsplit('/').next().is_some_and(|name| name.starts_with("install-") && name.ends_with(".sh"))
}

/// The files whose declared formats `homes` knows. A crate kept as research or as a test's fixture is not ours to list, nor is
/// one under .github: that is a repository's own check.
pub fn says_something(path: &str) -> bool {
    let aside = ["research/", "tests/", "fixtures/"].iter().any(|dir| path.starts_with(dir) || path.contains(&format!("/{dir}")));
    let manifest = (path == "Cargo.toml" || path.ends_with("/Cargo.toml")) && !aside && !path.starts_with(".github/");
    let workflow = path.starts_with(".github/workflows/") && (path.ends_with(".yml") || path.ends_with(".yaml"));
    manifest || workflow || (installs(path) && !aside) || AT_THE_ROOT.contains(&path)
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
