//! What the homes say of their things, read from the files whose formats they declare: a Cargo.toml (its line, what it is
//! built with), a workflow (whose workflows it calls), a script that installs a program at a pinned release (what it runs),
//! a few files at the root (`AT_THE_ROOT`), and GitHub's own description, website and fork parent. Pure: texts in, rows out.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result};
use serde_norway::Value as Yaml;
use toml::{Table, Value as Toml};

use crate::base::{Base, Relation, Seen, SeenRelation, SeenResting, SeenThing, Thing};
use crate::github::{Home, World, installs};
use crate::graphs::GRAPH;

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

    fn is_in(&self, id: &str, repo: &str) -> bool {
        self.things.iter().any(|thing| thing.id == id && thing.repo == repo)
    }

    fn of_repository(&self, repo: &str) -> Option<&str> {
        self.things.iter().find(|thing| thing.repo == repo && thing.path.is_none()).map(|thing| thing.id.as_str())
    }
}

fn relations(owners: &Owners, world: &World) -> Result<Vec<SeenRelation>> {
    let names = Names { owners, crates: crates_by_name(owners, world)?, world };
    let mut found = BTreeMap::new();
    for (repo, home) in &world.homes {
        for (file, text) in &home.texts {
            let Some(from) = owners.of_file(repo, file) else { continue };
            for (kind, to) in names.stated(repo, file, text)? {
                if to != from {
                    let relation = SeenRelation { from: from.to_owned(), kind, to, read_from: format!("{repo}: {file}") };
                    found.entry((relation.from.clone(), kind, relation.to.clone())).or_insert(relation);
                }
            }
        }
    }
    let parts = owners.things.iter().filter_map(|thing| crate_it_is_part_of(thing, owners, world));
    for relation in parts.chain(names.released_together()?).chain(names.graphed()) {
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

/// What the names in a file stand for: a crate, a repository, a release's tag.
struct Names<'world> {
    owners: &'world Owners<'world>,
    /// The thing each crate belongs to.
    crates: BTreeMap<String, String>,
    world: &'world World,
}

impl Names<'_> {
    fn whole(&self, repo: &str) -> Option<String> {
        self.owners.of_repository(repo).map(str::to_owned)
    }

    /// The relations one file states, by the format its name says it has.
    fn stated(&self, repo: &str, file: &str, text: &str) -> Result<BTreeSet<(Relation, String)>> {
        if file.starts_with(".github/workflows/") {
            let workflow: Yaml = serde_norway::from_str(text).with_context(|| format!("{repo}: {file}"))?;
            let called = uses(&workflow);
            return Ok(called.iter().filter_map(|repo| self.whole(repo)).map(|to| (Relation::CallsWorkflows, to)).collect());
        }
        if installs(file) {
            return Ok(self.installed(repo, file, text).into_iter().collect());
        }
        match file {
            "Makefile" => {
                let built = entries(text).filter_map(|line| self.of_release(crate_installed(line)?));
                return Ok(built.map(|to| (Relation::Runs, to)).collect());
            }
            "consumers" => {
                let known = entries(text).filter_map(|repo| self.whole(repo));
                return Ok(known.map(|to| (Relation::Knows, to)).collect());
            }
            // it speaks of files; `installed` asks it
            "generic" => return Ok(BTreeSet::new()),
            _ => {}
        }
        let table = parsed(text, repo, file)?;
        Ok(match file {
            // it speaks of several things of this home at once: `released_together`
            "release-plz.toml" => BTreeSet::new(),
            "idealkb.toml" | "devicebase.toml" => {
                let source = source_of(file, &table).and_then(|source| self.whole(source));
                source.map(|to| (Relation::Follows, to)).into_iter().collect()
            }
            "packaging/conveyor.toml" => {
                let taken = table.get("take").and_then(Toml::as_array).into_iter().flatten();
                let projects = taken.filter_map(|take| take.get("project").and_then(Toml::as_str));
                projects.filter_map(|repo| self.whole(repo)).map(|to| (Relation::Ships, to)).collect()
            }
            _ => dependencies(&table)
                .into_iter()
                .filter_map(|dependency| {
                    let by_repository = || dependency.repository.as_deref().and_then(|repo| self.whole(repo));
                    self.crates.get(&dependency.name).cloned().or_else(by_repository)
                })
                .map(|to| (Relation::BuiltWith, to))
                .collect(),
        })
    }

    /// The thing a repository releases under this name, or the whole of it when the release has no name of its own.
    fn of_release(&self, (repo, name): (&str, Option<&str>)) -> Option<String> {
        match name {
            Some(name) => self.crates.get(name).filter(|id| self.owners.is_in(id, repo)).cloned(),
            None => self.whole(repo),
        }
    }

    /// A home runs what its own script installs. A script that a source lays in every base that follows it is the source's:
    /// the source ships the program, and its bases have it by following.
    fn installed(&self, repo: &str, file: &str, text: &str) -> Option<(Relation, String)> {
        let program = self.of_release(entries(text).find_map(release_taken)?)?;
        let lays = |source: &str| {
            let generic = self.world.homes.get(source).and_then(|home| home.texts.get("generic"));
            generic.is_some_and(|list| entries(list).any(|laid| file == laid || file.ends_with(&format!("/{laid}"))))
        };
        if lays(repo) {
            return Some((Relation::Ships, program));
        }
        (!self.sources(repo).iter().any(|source| lays(source))).then_some((Relation::Runs, program))
    }

    /// The repositories whose files a base takes, by its pin files. A pin that does not parse is an error where `stated`
    /// reads it.
    fn sources(&self, repo: &str) -> Vec<String> {
        let Some(home) = self.world.homes.get(repo) else { return Vec::new() };
        ["idealkb.toml", "devicebase.toml"]
            .into_iter()
            .filter_map(|file| Some((file, home.texts.get(file)?.parse::<Table>().ok()?)))
            .filter_map(|(file, pin)| source_of(file, &pin).map(str::to_owned))
            .collect()
    }

    /// The programs release-plz gives one version, each with the one their group is named for. A group named for no thing
    /// of ours is a repository's own matter.
    fn released_together(&self) -> Result<Vec<SeenRelation>> {
        let mut found = Vec::new();
        for (repo, home) in &self.world.homes {
            let file = "release-plz.toml";
            let Some(text) = home.texts.get(file) else { continue };
            let table = parsed(text, repo, file)?;
            for package in table.get("package").and_then(Toml::as_array).into_iter().flatten() {
                let thing = |key: &str| package.get(key).and_then(Toml::as_str).and_then(|name| self.crates.get(name));
                let (Some(from), Some(to)) = (thing("name"), thing("version_group")) else { continue };
                if from != to {
                    let read_from = format!("{repo}: {file}");
                    found.push(SeenRelation { from: from.clone(), kind: Relation::ReleasedWith, to: to.clone(), read_from });
                }
            }
        }
        Ok(found)
    }

    /// What the repository graphs state of our tools: the graph's home knows each follower whose pin it speaks of, and a
    /// follower that holds a program's version at a key of a file of its own runs that program. A key of a Cargo.toml says
    /// that it is built with it, which is read there; a pin that is a line stands in a script or names a schema.
    fn graphed(&self) -> Vec<SeenRelation> {
        let mut found = Vec::new();
        for (repo, home) in &self.world.homes {
            for edge in home.edges.iter().filter(|edge| edge.kind == "tool") {
                let release = edge.source.as_deref().map(|source| (source, Some(edge.name.as_str())));
                let program = release.and_then(|release| self.of_release(release).or_else(|| self.whole(release.0)));
                let version_at = edge.pin.as_ref().filter(|pin| pin.key.is_some() && !pin.file.ends_with("Cargo.toml"));
                for follower in &edge.followers {
                    let Some(user) = self.whole(follower) else { continue };
                    if let (Some(program), Some(pin)) = (&program, version_at) {
                        let read_from = format!("{repo}: {GRAPH}, its pin in {follower}: {}", pin.file);
                        found.push(SeenRelation { from: user.clone(), kind: Relation::Runs, to: program.clone(), read_from });
                    }
                    if let Some(from) = self.whole(repo) {
                        found.push(SeenRelation { from, kind: Relation::Knows, to: user, read_from: format!("{repo}: {GRAPH}") });
                    }
                }
            }
        }
        found.retain(|relation| relation.from != relation.to);
        found
    }
}

/// The repository a pin file follows.
fn source_of<'pin>(file: &str, pin: &'pin Table) -> Option<&'pin str> {
    pin.get("source").and_then(Toml::as_str).or((file == "idealkb.toml").then_some(IDEALKB))
}

/// The entries of a plain list, one on a line, without its comments.
fn entries(list: &str) -> impl Iterator<Item = &str> {
    list.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#'))
}

/// The repository and the program's name in its tag (`ikb` of `ikb-v1.2.0`, none of `v1.2.0`) of the GitHub release a line
/// of a script downloads. The address may be the default of a variable:
/// `${BASE:-https://github.com/OWNER/NAME/releases/download}/ikb-v$version`.
fn release_taken(line: &str) -> Option<(&str, Option<&str>)> {
    let (_, address) = line.split_once("https://github.com/")?;
    let (repo, rest) = address.split_once("/releases/download")?;
    let tag = rest.trim_start_matches('}').strip_prefix('/')?;
    Some((repo, tag.split('$').next()?.strip_suffix("-v")))
}

/// The repository and the crate of a line that has cargo build a program from GitHub:
/// `cargo install --git https://github.com/OWNER/NAME --tag TAG CRATE`.
fn crate_installed(line: &str) -> Option<(&str, Option<&str>)> {
    let (_, options) = line.split_once("cargo install ")?;
    let (_, address) = options.split_once("--git https://github.com/")?;
    let mut words = address.split_whitespace();
    Some((words.next()?, Some(words.next_back()?)))
}

/// The crates of a home that belong to no thing here, by their folder: nobody would be shown their ties.
pub fn parts_on_no_page(base: &Base, world: &World) -> Vec<(String, String)> {
    let owners = Owners { things: &base.things };
    let is_crate = |text: &str| text.parse::<Table>().is_ok_and(|manifest| manifest.contains_key("package"));
    let mut parts = Vec::new();
    for (repo, home) in &world.homes {
        for (file, text) in &home.texts {
            let Some(folder) = file.strip_suffix("/Cargo.toml") else { continue };
            if owners.of_file(repo, file).is_none() && is_crate(text) {
                parts.push((repo.clone(), folder.to_owned()));
            }
        }
    }
    parts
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
