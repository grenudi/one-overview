//! What the homes say of their things, read from the files whose formats they declare: a Cargo.toml (its line, what it is
//! built with), a workflow (whose workflows it calls), idealkb.toml (what a base follows), packaging/conveyor.toml (which
//! packages a repository serves), and GitHub's own description, website and fork parent. Pure: texts in, rows out.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result};
use serde_norway::Value as Yaml;
use toml::{Table, Value as Toml};

use crate::base::{Base, Relation, Seen, SeenRelation, SeenResting, SeenThing, Thing};
use crate::github::{Home, World};

/// What an idealkb.toml follows when it names no source: the older pin files, whose format has only this one.
const IDEALKB: &str = "grenudi/ideal-knowledge-base";

pub fn seen(base: &Base, world: &World) -> Result<Seen> {
    let mut things: Vec<SeenThing> = base
        .things
        .iter()
        .map(|thing| {
            Ok(SeenThing {
                thing: thing.id.clone(),
                line: line_of(thing, world)?,
                fork_of: fork_of(&thing.repo, world),
                site: site_of(thing, world),
            })
        })
        .collect::<Result<_>>()?;
    let mut resting: Vec<SeenResting> = base
        .resting
        .iter()
        .map(|row| SeenResting {
            repo: row.repo.clone(),
            line: world.repositories.get(&row.repo).and_then(|repository| said(repository.description.as_deref())),
            fork_of: fork_of(&row.repo, world),
        })
        .collect();
    things.sort();
    resting.sort();
    Ok(Seen { things, resting, relations: relations(&Owners { things: &base.things }, world)? })
}

fn fork_of(repo: &str, world: &World) -> Option<String> {
    world.homes.get(repo).and_then(|home| home.fork_of.clone())
}

/// The site its repository names, when it is the thing's own: not a part's, not a fork's (that is its upstream's), and not
/// the repository itself again.
fn site_of(thing: &Thing, world: &World) -> Option<String> {
    let repository = world.repositories.get(&thing.repo).filter(|repository| !repository.fork && thing.path.is_none())?;
    said(repository.homepage.as_deref()).filter(|site| !site.starts_with("https://github.com/"))
}

/// The thing's one line: the one given here where its home has none, else its Cargo.toml's, else its repository's.
fn line_of(thing: &Thing, world: &World) -> Result<Option<String>> {
    if thing.line.is_some() {
        return Ok(thing.line.clone());
    }
    let Some(path) = &thing.path else {
        return Ok(world.repositories.get(&thing.repo).and_then(|repository| said(repository.description.as_deref())));
    };
    let manifest = format!("{path}/Cargo.toml");
    let Some(text) = world.homes.get(&thing.repo).and_then(|home| home.texts.get(&manifest)) else {
        return Ok(None);
    };
    let manifest = parsed(text, &thing.repo, &manifest)?;
    Ok(said(manifest.get("package").and_then(|package| package.get("description")).and_then(Toml::as_str)))
}

fn said(line: Option<&str>) -> Option<String> {
    line.map(str::trim).filter(|line| !line.is_empty()).map(str::to_owned)
}

/// Which thing a place in a repository belongs to.
struct Owners<'base> {
    things: &'base [Thing],
}

impl Owners<'_> {
    /// The thing whose path holds this file, else the thing that is the whole repository.
    fn of_file(&self, repo: &str, file: &str) -> Option<&str> {
        let holds = |thing: &&Thing| thing.path.as_ref().is_some_and(|path| file.starts_with(&format!("{path}/")));
        let part = self.things.iter().filter(|thing| thing.repo == repo).find(holds);
        part.map(|thing| thing.id.as_str()).or_else(|| self.of_repository(repo))
    }

    fn of_repository(&self, repo: &str) -> Option<&str> {
        self.things.iter().find(|thing| thing.repo == repo && thing.path.is_none()).map(|thing| thing.id.as_str())
    }
}

fn relations(owners: &Owners, world: &World) -> Result<Vec<SeenRelation>> {
    let crates = crates_by_name(owners, world)?;
    let mut found = BTreeMap::new();
    for (repo, home) in &world.homes {
        for (file, text) in &home.texts {
            let Some(from) = owners.of_file(repo, file) else { continue };
            for (kind, to) in stated(repo, file, text, owners, &crates)? {
                if to != from {
                    let relation = SeenRelation { from: from.to_owned(), kind, to, read_from: format!("{repo}: {file}") };
                    found.entry((relation.from.clone(), kind, relation.to.clone())).or_insert(relation);
                }
            }
        }
    }
    for relation in owners.things.iter().filter_map(|thing| crate_it_is_part_of(thing, owners, world)) {
        found.entry((relation.from.clone(), relation.kind, relation.to.clone())).or_insert(relation);
    }
    Ok(found.into_values().collect())
}

/// A thing that is one Rust file has no manifest of its own: it is compiled as part of the crate around it, and cannot be
/// had without it.
fn crate_it_is_part_of(thing: &Thing, owners: &Owners, world: &World) -> Option<SeenRelation> {
    let file = thing.path.as_ref().filter(|path| path.ends_with(".rs"))?;
    let home = world.homes.get(&thing.repo)?;
    let manifests = Path::new(file).ancestors().skip(1).map(|dir| dir.join("Cargo.toml"));
    let manifest = manifests.filter_map(|path| path.to_str().map(str::to_owned)).find(|path| home.texts.contains_key(path))?;
    let whole = owners.of_file(&thing.repo, &manifest).filter(|whole| *whole != thing.id)?;
    let read_from = format!("{}: {file} is part of {manifest}", thing.repo);
    Some(SeenRelation { from: thing.id.clone(), kind: Relation::BuiltWith, to: whole.to_owned(), read_from })
}

/// The relations one file states, by the format its name says it has.
fn stated(
    repo: &str,
    file: &str,
    text: &str,
    owners: &Owners,
    crates: &BTreeMap<String, String>,
) -> Result<BTreeSet<(Relation, String)>> {
    let whole = |repo: &str| owners.of_repository(repo).map(str::to_owned);
    if file.starts_with(".github/workflows/") {
        let workflow: Yaml = serde_norway::from_str(text).with_context(|| format!("{repo}: {file}"))?;
        return Ok(uses(&workflow).iter().filter_map(|repo| whole(repo)).map(|to| (Relation::CallsWorkflows, to)).collect());
    }
    let table = parsed(text, repo, file)?;
    Ok(match file {
        "idealkb.toml" => {
            let source = table.get("source").and_then(Toml::as_str).unwrap_or(IDEALKB);
            whole(source).map(|to| (Relation::Follows, to)).into_iter().collect()
        }
        "packaging/conveyor.toml" => {
            let taken = table.get("take").and_then(Toml::as_array).into_iter().flatten();
            let projects = taken.filter_map(|take| take.get("project").and_then(Toml::as_str));
            projects.filter_map(whole).map(|to| (Relation::Ships, to)).collect()
        }
        _ => dependencies(&table)
            .into_iter()
            .filter_map(|dependency| {
                let by_repository = || dependency.repository.as_deref().and_then(whole);
                crates.get(&dependency.name).cloned().or_else(by_repository)
            })
            .map(|to| (Relation::BuiltWith, to))
            .collect(),
    })
}

fn crates_by_name(owners: &Owners, world: &World) -> Result<BTreeMap<String, String>> {
    let mut crates = BTreeMap::new();
    for (repo, home) in &world.homes {
        for (file, table) in manifests(repo, home)? {
            let name = table.get("package").and_then(|package| package.get("name")).and_then(Toml::as_str);
            if let (Some(name), Some(owner)) = (name, owners.of_file(repo, file)) {
                crates.insert(name.to_owned(), owner.to_owned());
            }
        }
    }
    Ok(crates)
}

fn manifests<'home>(repo: &str, home: &'home Home) -> Result<Vec<(&'home str, Table)>> {
    let named = home.texts.iter().filter(|(file, _)| file.ends_with("Cargo.toml"));
    named.map(|(file, text)| Ok((file.as_str(), parsed(text, repo, file)?))).collect()
}

struct Dependency {
    name: String,
    /// OWNER/NAME, when it is taken from GitHub by git.
    repository: Option<String>,
}

/// What a crate needs to be built and run: its dependencies and build-dependencies, a target's too; not its tests'.
fn dependencies(manifest: &Table) -> Vec<Dependency> {
    let targets = manifest.get("target").and_then(Toml::as_table).into_iter().flat_map(Table::values).filter_map(Toml::as_table);
    std::iter::once(manifest)
        .chain(targets)
        .flat_map(|table| ["dependencies", "build-dependencies"].map(|key| table.get(key)))
        .flatten()
        .filter_map(Toml::as_table)
        .flatten()
        .map(|(key, value)| {
            let field = |name: &str| value.get(name).and_then(Toml::as_str);
            let git = field("git").and_then(|url| url.strip_prefix("https://github.com/"));
            Dependency {
                name: field("package").unwrap_or(key).to_owned(),
                repository: git.map(|repo| repo.trim_end_matches(".git").to_owned()),
            }
        })
        .collect()
}

/// The repositories whose workflows or actions a workflow's `uses` name (OWNER/NAME/PATH@REF), wherever they stand in it.
fn uses(value: &Yaml) -> BTreeSet<String> {
    match value {
        Yaml::Mapping(mapping) => mapping
            .iter()
            .flat_map(|(key, value)| match (key.as_str(), value.as_str()) {
                (Some("uses"), Some(used)) => used_repository(used).into_iter().collect(),
                _ => uses(value),
            })
            .collect(),
        Yaml::Sequence(sequence) => sequence.iter().flat_map(uses).collect(),
        _ => BTreeSet::new(),
    }
}

fn used_repository(used: &str) -> Option<String> {
    let mut parts = used.split('@').next()?.split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    (owner != ".").then(|| format!("{owner}/{name}"))
}

fn parsed(text: &str, repo: &str, file: &str) -> Result<Table> {
    text.parse().with_context(|| format!("{repo}: {file}"))
}
