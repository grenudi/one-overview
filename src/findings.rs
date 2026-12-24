//! What the overview misses, each finding with what to do about it. Pure: the base and the world in, lines out.

use std::collections::BTreeSet;

use crate::base::{Base, Seen};
use crate::github::World;
use crate::homes;

/// silent_sites: the sites named in `now` that gave no page.
pub fn all(base: &Base, world: &World, now: &Seen, silent_sites: &BTreeSet<String>) -> Vec<String> {
    [
        unplaced(base, world),
        unplaced_parts(base, world),
        gone(base, world),
        archived(base, world),
        without_a_line(now),
        dead_sites(now, silent_sites),
        changed(&base.seen, now),
    ]
    .concat()
}

fn dead_sites(now: &Seen, silent_sites: &BTreeSet<String>) -> Vec<String> {
    let named = now.things.iter().filter_map(|seen| seen.site.as_ref().map(|site| (&seen.thing, site)));
    named
        .filter(|(_, site)| silent_sites.contains(*site))
        .map(|(thing, site)| format!("{thing}: its site {site} gives no page"))
        .collect()
}

fn unplaced(base: &Base, world: &World) -> Vec<String> {
    let things = base.things.iter().map(|thing| &thing.repo);
    let known: BTreeSet<&String> = things.chain(base.resting.iter().map(|row| &row.repo)).collect();
    let missing = world.repositories.keys().filter(|repo| !known.contains(repo));
    missing.map(|repo| format!("{repo}: on no page. Place it with `ikb place`, or say why it rests with `ikb rest`")).collect()
}

fn unplaced_parts(base: &Base, world: &World) -> Vec<String> {
    let parts = homes::parts_on_no_page(base, world);
    parts
        .iter()
        .map(|(repo, folder)| format!("{repo}: {folder} is on no page. Place it with `ikb place --path {folder}`"))
        .collect()
}

fn gone(base: &Base, world: &World) -> Vec<String> {
    let mut lines = Vec::new();
    for thing in &base.things {
        let Some(home) = world.homes.get(&thing.repo) else {
            lines.push(format!(
                "{}: its home {} is not a public repository of the accounts now: renamed, moved or gone",
                thing.id, thing.repo
            ));
            continue;
        };
        if let Some(path) = &thing.path {
            let there = home.files.iter().any(|file| file == path || file.starts_with(&format!("{path}/")));
            if !there {
                lines.push(format!("{}: {} has no {path} now", thing.id, thing.repo));
            }
        }
    }
    let resting = base.resting.iter().filter(|row| !world.repositories.contains_key(&row.repo));
    lines.extend(resting.map(|row| format!("{}: rests here, but is not a public repository of the accounts now", row.repo)));
    lines
}

fn archived(base: &Base, world: &World) -> Vec<String> {
    let is_archived = |repo: &str| world.repositories.get(repo).is_some_and(|repository| repository.archived);
    let ended = base.things.iter().filter(|thing| is_archived(&thing.repo));
    ended.map(|thing| format!("{}: on a page, but its home {} is archived", thing.id, thing.repo)).collect()
}

fn without_a_line(now: &Seen) -> Vec<String> {
    let silent = now.things.iter().filter(|seen| seen.line.is_none());
    silent.map(|seen| format!("{}: its home says no line of what it is for", seen.thing)).collect()
}

fn changed(kept: &Seen, now: &Seen) -> Vec<String> {
    let differ = differing(&kept.things, &now.things, |row| row.thing.clone())
        .into_iter()
        .chain(differing(&kept.resting, &now.resting, |row| row.repo.clone()))
        .chain(differing(&kept.relations, &now.relations, |row| format!("{} {:?} {}", row.from, row.kind, row.to)));
    differ.map(|name| format!("{name}: its home says something else now. Run `make gather` and land it")).collect()
}

/// The names of the rows that are in one list and not in the other.
fn differing<Row: Ord>(kept: &[Row], now: &[Row], name: impl Fn(&Row) -> String) -> BTreeSet<String> {
    let kept: BTreeSet<&Row> = kept.iter().collect();
    let now: BTreeSet<&Row> = now.iter().collect();
    kept.symmetric_difference(&now).map(|row| name(row)).collect()
}
