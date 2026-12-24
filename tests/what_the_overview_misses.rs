//! The check, on a small world made here: it is quiet when the overview is whole, and names each thing it misses.

use std::collections::BTreeSet;

use overview::base::{Account, Base, Relation, Resting, Seen, Thing};
use overview::github::{Home, Repository, World, says_something};
use overview::{findings, graphs, homes};

#[test]
fn a_crate_of_research_of_a_test_or_of_the_repositorys_own_checks_is_not_read() {
    for read in ["Cargo.toml", "saw/Cargo.toml", ".github/workflows/r.yml", "bin/install-saw.sh", "consumers"] {
        assert!(says_something(read), "{read}");
    }
    for aside in ["research/try/Cargo.toml", "saw/tests/a/Cargo.toml", ".github/land-check/Cargo.toml", "saw/consumers"] {
        assert!(!says_something(aside), "{aside}");
    }
}

fn thing(id: &str, repo: &str, path: Option<&str>) -> Thing {
    Thing { id: id.into(), repo: repo.into(), path: path.map(Into::into), line: None }
}

fn repository(name: &str) -> Repository {
    Repository {
        full_name: name.into(),
        description: Some(format!("what {name} is for")),
        homepage: None,
        fork: false,
        archived: false,
        private: false,
    }
}

fn home(files: &[(&str, &str)]) -> Home {
    Home {
        files: files.iter().map(|(path, _)| (*path).to_owned()).collect(),
        texts: files.iter().map(|(path, text)| ((*path).to_owned(), (*text).to_owned())).collect(),
        ..Home::default()
    }
}

/// A library, a repository of two tools, a base that follows one of them, and a fork.
fn world() -> World {
    let library = "[package]\nname = 'words'\n";
    let tool = "[package]\nname = 'saw'\ndescription = 'cuts'\n[dependencies]\nwords = '1'\nserde = '1'\n";
    let other = "[package]\nname = 'plane'\ndescription = 'smooths'\n\
                 [dependencies]\ntree = { git = 'https://github.com/us/editor', package = 'syntax' }\n\
                 [dev-dependencies]\nsaw = '1'\n";
    let workflow =
        "jobs:\n  release:\n    uses: us/words/.github/workflows/release.yml@v1\n  own:\n    steps:\n      - uses: ./here\n";
    let homes = [
        ("us/words", home(&[("Cargo.toml", library)])),
        ("us/tools", home(&[("saw/Cargo.toml", tool), ("plane/Cargo.toml", other), (".github/workflows/r.yml", workflow)])),
        ("us/notes", home(&[("idealkb.toml", "source = 'us/words'\nversion = '1'\n")])),
        ("us/editor", Home { fork_of: Some("them/editor".into()), ..Home::default() }),
    ];
    World {
        repositories: homes.iter().map(|(name, _)| ((*name).to_owned(), repository(name))).collect(),
        homes: homes.into_iter().map(|(name, home)| (name.to_owned(), home)).collect(),
    }
}

fn base_of(things: Vec<Thing>) -> Base {
    Base { accounts: vec![Account { id: "us".into() }], things, resting: vec![], seen: Seen::default() }
}

/// The base that has every thing of `world`, and has read it.
fn whole_base() -> Base {
    let mut base = base_of(vec![
        thing("words", "us/words", None),
        thing("tools", "us/tools", None),
        thing("saw", "us/tools", Some("saw")),
        thing("plane", "us/tools", Some("plane")),
        thing("notes", "us/notes", None),
        thing("editor", "us/editor", None),
    ]);
    base.seen = homes::seen(&base, &world()).unwrap();
    base
}

fn missed(base: &Base, world: &World) -> Vec<String> {
    findings::all(base, world, &homes::seen(base, world).unwrap(), &BTreeSet::new())
}

#[test]
fn a_site_that_gives_no_page_is_named_and_a_forks_site_is_not_its_own() {
    let mut world = world();
    for repo in ["us/notes", "us/editor", "us/words"] {
        world.repositories.get_mut(repo).unwrap().homepage = Some(format!("https://example.org/{repo}"));
    }
    world.repositories.get_mut("us/editor").unwrap().fork = true;
    let mut base = whole_base();
    base.seen = homes::seen(&base, &world).unwrap();
    let sites: Vec<&str> = base.seen.things.iter().filter_map(|seen| seen.site.as_deref()).collect();
    assert_eq!(sites, ["https://example.org/us/notes", "https://example.org/us/words"]);

    let silent = BTreeSet::from(["https://example.org/us/notes".to_owned()]);
    assert_eq!(findings::all(&base, &world, &base.seen, &silent), ["notes: its site https://example.org/us/notes gives no page"]);
}

#[test]
fn a_whole_overview_has_no_findings() {
    assert_eq!(missed(&whole_base(), &world()), Vec::<String>::new());
}

#[test]
fn relations_are_read_from_the_files_that_state_them() {
    let read: Vec<(String, Relation, String)> =
        whole_base().seen.relations.into_iter().map(|row| (row.from, row.kind, row.to)).collect();
    let expected = [
        ("notes", Relation::Follows, "words"),
        ("plane", Relation::BuiltWith, "editor"),
        ("saw", Relation::BuiltWith, "words"),
        ("tools", Relation::CallsWorkflows, "words"),
    ];
    assert_eq!(read, expected.map(|(from, kind, to)| (from.to_owned(), kind, to.to_owned())));
}

#[test]
fn a_base_whose_pin_names_no_source_follows_idealkb() {
    let idealkb = "grenudi/ideal-knowledge-base";
    let mut world = world();
    world.homes.insert(idealkb.into(), home(&[]));
    world.homes.insert("us/notes".into(), home(&[("idealkb.toml", "version = '1'\n")]));
    let base = base_of(vec![thing("notes", "us/notes", None), thing("idealkb", idealkb, None)]);
    let read = homes::seen(&base, &world).unwrap().relations;
    assert_eq!(read.iter().map(|row| (row.kind, row.to.as_str())).collect::<Vec<_>>(), [(Relation::Follows, "idealkb")]);
}

#[test]
fn a_thing_that_is_one_file_of_a_crate_is_built_with_that_crate() {
    let mut world = world();
    world.homes.insert("us/words".into(), home(&[("Cargo.toml", "[package]\nname = 'words'\n"), ("src/spell.rs", "")]));
    let base = base_of(vec![thing("words", "us/words", None), thing("spell", "us/words", Some("src/spell.rs"))]);
    let read = homes::seen(&base, &world).unwrap().relations;
    let ties: Vec<_> = read.iter().map(|row| (row.from.as_str(), row.kind, row.to.as_str())).collect();
    assert_eq!(ties, [("spell", Relation::BuiltWith, "words")]);
    assert_eq!(read[0].read_from, "us/words: src/spell.rs is part of Cargo.toml");
}

/// What one of `world`'s things is tied to, once its home holds these files.
fn ties_with(id: &str, repo: &str, files: &[(&str, &str)]) -> Vec<(Relation, String)> {
    let mut world = world();
    world.homes.insert(repo.into(), home(files));
    ties_of(id, &world)
}

fn ties_of(id: &str, world: &World) -> Vec<(Relation, String)> {
    let read = homes::seen(&whole_base(), world).unwrap().relations;
    read.into_iter().filter(|row| row.from == id).map(|row| (row.kind, row.to)).collect()
}

const INSTALLS_SAW: &str =
    "version=\"${SAW_VERSION:-1.2.0}\"\nbase=\"https://github.com/us/tools/releases/download/saw-v$version\"\n";

#[test]
fn a_program_that_a_script_installs_at_a_pinned_release_is_run() {
    let commented = format!("# not https://github.com/us/tools/releases/download/plane-v$version\n{INSTALLS_SAW}");
    let files = [
        ("bin/install-saw.sh", commented.as_str()),
        ("scripts/install-words.sh", "base=\"${WORDS_BASE:-https://github.com/us/words/releases/download}/v$version\"\n"),
        ("bin/install-lathe.sh", "base=\"https://github.com/them/lathe/releases/download/lathe-v$version\"\n"),
    ];
    assert_eq!(ties_with("notes", "us/notes", &files), [(Relation::Runs, "saw".into()), (Relation::Runs, "words".into())]);
}

#[test]
fn a_program_that_a_makefile_has_cargo_build_from_its_repository_is_run() {
    let makefile = "SAW := saw-v1.2.0\n# cargo install --git https://github.com/us/tools --tag old plane\nbin/saw:\n\
                    \tcargo install --locked -q --git https://github.com/us/tools --tag $(SAW) --root bin saw\n\
                    \tcargo install --git https://github.com/them/lathe lathe\n";
    assert_eq!(ties_with("notes", "us/notes", &[("Makefile", makefile)]), [(Relation::Runs, "saw".into())]);
}

#[test]
fn an_installer_that_a_source_lays_in_its_bases_is_shipped_by_the_source() {
    let mut world = world();
    let generic = "# what a base takes\nqueries/next.sql\nbin/install-saw.sh\n";
    world.homes.insert("us/words".into(), home(&[("generic", generic), ("bin/install-saw.sh", INSTALLS_SAW)]));
    let pin = "source = 'us/words'\nversion = '1'\n";
    world.homes.insert("us/notes".into(), home(&[("idealkb.toml", pin), ("old/bin/install-saw.sh", INSTALLS_SAW)]));
    assert_eq!(ties_of("words", &world), [(Relation::Ships, "saw".into())]);
    assert_eq!(ties_of("notes", &world), [(Relation::Follows, "words".into())]);
}

#[test]
fn a_phones_base_follows_the_source_of_its_device_layer() {
    let files = [("devicebase.toml", "source = 'us/words'\nversion = '1'\n")];
    assert_eq!(ties_with("notes", "us/notes", &files), [(Relation::Follows, "words".into())]);
}

#[test]
fn a_source_knows_the_consumers_on_its_list_and_one_that_is_on_no_page_is_not_named() {
    let files = [("consumers", "# who uses it\n\nus/notes\nus/elsewhere\n")];
    assert_eq!(ties_with("words", "us/words", &files), [(Relation::Knows, "notes".into())]);
}

/// As rhizoid 0.8.1 prints a graph: a tool at a key, one in a Cargo.toml, one at a line, one of a follower on no page, a fork.
const EDGES: &str = r#"{"$schema": "https://example.org/edges.schema.json", "rhizoid": "0.8.1", "edges": [
  {"kind": "tool", "name": "saw", "source": "us/tools", "followers": ["us/notes", "us/elsewhere"], "moved_by": "a job",
   "pin": {"file": "bench.toml", "key": "tools.saw"}},
  {"kind": "tool", "name": "plane", "source": "us/tools", "followers": ["us/notes"], "pin": {"file": "Cargo.toml", "key": "a.b"}},
  {"kind": "tool", "name": "plane", "source": "us/tools", "followers": ["us/editor"], "pin": {"file": "x.toml", "line": "v={version}"}},
  {"kind": "fork", "name": "us/editor", "source": "them/editor", "followers": ["us/editor"], "pin": null}]}"#;

#[test]
fn a_graph_says_who_runs_a_tool_it_pins_and_whom_its_home_reaches_into() {
    let mut world = world();
    world.homes.get_mut("us/words").unwrap().edges = graphs::parse(EDGES).unwrap();
    let ours = "us/notes".to_owned();
    assert_eq!(ties_of("notes", &world), [(Relation::Runs, "saw".into()), (Relation::Follows, "words".into())]);
    assert_eq!(ties_of("words", &world), [(Relation::Knows, "editor".into()), (Relation::Knows, "notes".into())]);
    assert!(ties_of("editor", &world).is_empty());
    let read = homes::seen(&whole_base(), &world).unwrap().relations;
    let runs = read.iter().find(|row| row.kind == Relation::Runs).unwrap();
    assert_eq!(runs.read_from, format!("us/words: rhizoid.graph.toml, its pin in {ours}: bench.toml"));
}

#[test]
fn an_answer_that_is_no_graphs_edges_is_refused() {
    assert!(graphs::parse("{\"readable\": \"yes\"}").is_err());
}

#[test]
fn programs_of_one_version_group_are_released_with_the_one_it_is_named_for() {
    let mut world = world();
    let release = "[[package]]\nname = 'saw'\nversion_group = 'saw'\n\
                   [[package]]\nname = 'plane'\nversion_group = 'saw'\n[[package]]\nname = 'words'\n";
    world.homes.get_mut("us/tools").unwrap().texts.insert("release-plz.toml".into(), release.into());
    let read = homes::seen(&whole_base(), &world).unwrap().relations;
    let together: Vec<_> = read.iter().filter(|row| row.kind == Relation::ReleasedWith).collect();
    assert_eq!(together.len(), 1, "{together:?}");
    assert_eq!((together[0].from.as_str(), together[0].to.as_str()), ("plane", "saw"));
    assert_eq!(together[0].read_from, "us/tools: release-plz.toml");
}

#[test]
fn a_crate_of_a_home_that_is_no_thing_here_is_named() {
    let mut base = whole_base();
    base.things.retain(|thing| thing.id != "tools");
    let mut world = world();
    let tools = world.homes.get_mut("us/tools").unwrap();
    tools.texts.insert("Cargo.toml".into(), "[workspace]\nmembers = ['saw', 'plane', 'lathe']\n".into());
    tools.texts.insert("lathe/Cargo.toml".into(), "[package]\nname = 'lathe'\n".into());
    base.seen = homes::seen(&base, &world).unwrap();
    assert_eq!(missed(&base, &world), ["us/tools: lathe is on no page. Place it with `ikb place --path lathe`"]);
}

#[test]
fn a_part_takes_its_line_from_its_own_manifest() {
    let base = whole_base();
    let line = |id: &str| base.seen.things.iter().find(|seen| seen.thing == id).unwrap().line.clone();
    assert_eq!(line("saw").as_deref(), Some("cuts"));
    assert_eq!(line("tools").as_deref(), Some("what us/tools is for"));
}

#[test]
fn a_new_public_repository_is_missed_until_it_is_placed_or_rests() {
    let mut world = world();
    world.repositories.insert("us/new".into(), repository("us/new"));
    let mut base = whole_base();
    let found = missed(&base, &world);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].starts_with("us/new: on no page"));

    base.resting.push(Resting { repo: "us/new".into() });
    assert!(!missed(&base, &world).iter().any(|finding| finding.contains("on no page")));
}

#[test]
fn a_home_that_is_gone_is_named() {
    let mut world = world();
    world.repositories.remove("us/words");
    world.homes.remove("us/words");
    assert!(missed(&whole_base(), &world).iter().any(|finding| finding.starts_with("words: its home us/words is not")));
}

#[test]
fn a_part_that_moved_inside_its_repository_is_named() {
    let mut world = world();
    let tools = world.homes.get_mut("us/tools").unwrap();
    tools.files.remove("saw/Cargo.toml");
    tools.texts.remove("saw/Cargo.toml");
    assert!(missed(&whole_base(), &world).contains(&"saw: us/tools has no saw now".to_owned()));
}

#[test]
fn a_changed_line_or_relation_asks_for_a_new_reading() {
    let mut world = world();
    world.repositories.get_mut("us/notes").unwrap().description = Some("something else".into());
    world.homes.get_mut("us/words").unwrap().texts.insert("idealkb.toml".into(), "source = 'us/notes'".into());
    let found = missed(&whole_base(), &world);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found.iter().all(|finding| finding.contains("make gather")));
}

#[test]
fn an_archived_home_is_named() {
    let mut world = world();
    world.repositories.get_mut("us/notes").unwrap().archived = true;
    assert_eq!(missed(&whole_base(), &world), ["notes: on a page, but its home us/notes is archived"]);
}

#[test]
fn a_renamed_home_is_named_under_both_its_names() {
    let mut world = world();
    world.repositories.remove("us/notes");
    let home = world.homes.remove("us/notes").unwrap();
    world.repositories.insert("us/journal".into(), repository("us/journal"));
    world.homes.insert("us/journal".into(), home);
    let found = missed(&whole_base(), &world);
    assert!(found.iter().any(|finding| finding.starts_with("us/journal: on no page")), "{found:?}");
    assert!(found.iter().any(|finding| finding.starts_with("notes: its home us/notes is not")), "{found:?}");
}
