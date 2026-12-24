//! The state of each place, made from what its base answers (the JSON tad writes, as captured from two of our bases and
//! cut short) and from what landed in its home.

use std::collections::BTreeMap;

use jiff::Timestamp;

use overview::base::Thing;
use overview::now::{Answers, Fact, Landed, Landing, Place, State, What, state};

const NEXT: &str = r#"[
{"id":"surya-root-clock","status":"in-progress","about":"surya-bare-root-first-boot","title":"surya's Debian root knows the time, so its health reports carry the right date","waits":null,"blocked_on":null},
{"id":"surya-root-keys-only","status":"open","about":"surya-bare-root-default","title":"The root's sshd offers keys only: no password method","waits":null,"blocked_on":null},
{"id":"surya-sim-back-measured","status":"open","about":null,"title":"The modem is measured again with the SIM back","waits":"one moment of the author's hands","blocked_on":null},
{"id":"surya-kept-words-when","status":"open","about":null,"title":"Which ends of a kernel keep its last words","waits":"a part that is not there yet","blocked_on":null},
{"id":"saw-cuts-faster","status":"in-progress","about":"saw","title":"The saw cuts faster","waits":"the owner of the shelf","blocked_on":null},
{"id":"plane-smooths","status":"open","about":null,"title":"plane: the sole is flat","waits":null,"blocked_on":null}
]"#;
const READY: &str = r#"[
{"id":"surya-root-clock","stands":"ready","status":"in-progress","about":"surya-bare-root-first-boot","title":"surya's Debian root knows the time, so its health reports carry the right date"},
{"id":"surya-root-keys-only","stands":"ready","status":"open","about":"surya-bare-root-default","title":"The root's sshd offers keys only: no password method"},
{"id":"plane-smooths","stands":"ready","status":"open","about":null,"title":"plane: the sole is flat"}
]"#;
const WAITS: &str = r#"[
{"id":"surya-sim-back-measured","kind":"hands","age_days":2,"text":"one moment of the author's hands, for three things together"},
{"id":"surya-kept-words-when","kind":"missing","age_days":1,"text":"a part that is not there yet"}
]"#;

fn thing(id: &str, repo: &str, path: Option<&str>) -> Thing {
    Thing { id: id.into(), repo: repo.into(), path: path.map(Into::into), line: None }
}

/// A phone's lab with a base, two tools in a repository without one, and a fork.
fn things() -> Vec<Thing> {
    vec![
        thing("lab", "us/lab", None),
        thing("saw", "us/tools", Some("saw")),
        thing("plane", "us/tools", Some("plane")),
        thing("edge", "us/tools", Some("edge")),
        thing("editor", "us/editor", None),
    ]
}

fn read_at() -> Timestamp {
    "2026-12-24T03:00:00Z".parse().unwrap()
}

fn lab_answers(waits: Option<&str>) -> Answers {
    Answers {
        repo: "us/lab".into(),
        at: "7f7ee39".into(),
        next: Some(serde_json::from_str(NEXT).unwrap()),
        ready: Some(serde_json::from_str(READY).unwrap()),
        waits: waits.map(|rows| serde_json::from_str(rows).unwrap()),
    }
}

fn landing(at: &str, subject: &str) -> Landing {
    Landing { at: at.parse().unwrap(), subject: subject.into() }
}

fn read(waits: Option<&str>) -> State {
    let landed = BTreeMap::from([
        (
            "lab".to_owned(),
            Landed::Since(vec![
                landing("2026-12-24T02:40:54Z", "chore: gathered reports use stand-ins before they are committed (#630)"),
                landing("2026-12-20T02:35:32Z", "feat(root): the parts touch and sensors, not yet composed (#629)"),
            ]),
        ),
        ("saw".to_owned(), Landed::Since(vec![])),
        ("editor".to_owned(), Landed::Fork),
    ]);
    state(&things(), &[lab_answers(waits)], &landed, read_at())
}

fn place<'state>(state: &'state State, thing: &str) -> &'state Place {
    state.places.iter().find(|place| place.thing == thing).unwrap()
}

fn fact<'state>(state: &'state State, thing: &str, what: What) -> Option<&'state Fact> {
    state.facts.iter().find(|fact| fact.thing == thing && fact.what == what)
}

fn said<'state>(state: &'state State, thing: &str, what: What) -> (u32, Option<&'state str>) {
    let fact = fact(state, thing, what).unwrap_or_else(|| panic!("{thing} has no {what:?}"));
    (fact.count, fact.says.as_deref())
}

#[test]
fn every_thing_is_a_place_read_at_a_moment_from_somewhere() {
    let state = read(Some(WAITS));
    let places: Vec<&str> = state.places.iter().map(|place| place.thing.as_str()).collect();
    assert_eq!(places, ["edge", "editor", "lab", "plane", "saw"]);
    assert_eq!(place(&state, "lab").read_at, "2026-12-24T03:00:00Z");
    assert_eq!(place(&state, "lab").read_from, "us/lab at 7f7ee39; its commits");
    assert!(place(&state, "lab").whole_home && !place(&state, "saw").whole_home, "the saw is spoken of only by another's base");
}

#[test]
fn a_part_of_a_repository_is_said_only_what_names_it() {
    let mut things = things();
    things.push(thing("chisel", "us/lab", Some("chisel")));
    let state = state(&things, &[lab_answers(Some(WAITS))], &BTreeMap::new(), read_at());
    assert!(!place(&state, "chisel").whole_home);
}

#[test]
fn every_kind_of_fact_is_one_the_table_holds() {
    let tables = include_str!("../tables.toml");
    let kinds = [
        What::Doing,
        What::Waits,
        What::Hands,
        What::Money,
        What::Post,
        What::Direction,
        What::Unnamed,
        What::Elsewhere,
        What::Next,
        What::Landed,
    ];
    for kind in kinds {
        let written = serde_json::to_string(&kind).unwrap();
        assert!(tables.contains(&written), "tables.toml holds no {written}");
    }
}

#[test]
fn the_latest_said_is_not_a_releases_own_while_another_commit_tells_more() {
    let landed = BTreeMap::from([(
        "lab".to_owned(),
        Landed::Since(vec![
            landing("2026-12-24T02:00:00Z", "chore: release (#9)"),
            landing("2026-12-23T02:00:00Z", "fix: the saw starts cold (#8)"),
        ]),
    )]);
    let state = state(&things(), &[lab_answers(None)], &landed, read_at());
    assert_eq!(said(&state, "lab", What::Landed), (1, Some("the saw starts cold")));
}

#[test]
fn where_only_releases_landed_no_commit_is_said() {
    let landed =
        BTreeMap::from([("lab".to_owned(), Landed::Since(vec![landing("2026-12-24T02:00:00Z", "chore: release (#9)")]))]);
    let state = state(&things(), &[lab_answers(None)], &landed, read_at());
    assert_eq!(fact(&state, "lab", What::Landed), None);
    assert_eq!(place(&state, "lab").landed_week, Some(1));
}

#[test]
fn a_base_says_what_is_in_progress_and_what_comes_next() {
    let state = read(Some(WAITS));
    let doing = "surya's Debian root knows the time, so its health reports carry the right date";
    assert_eq!(said(&state, "lab", What::Doing), (1, Some(doing)));
    assert_eq!(said(&state, "lab", What::Next), (1, Some("The root's sshd offers keys only: no password method")));
}

#[test]
fn what_waits_on_the_author_is_counted_by_its_kind_and_the_rest_apart() {
    let state = read(Some(WAITS));
    let longest = "one moment of the author's hands, for three things together";
    assert_eq!(said(&state, "lab", What::Waits), (1, Some(longest)));
    assert_eq!(fact(&state, "lab", What::Waits).unwrap().day.unwrap().to_string(), "2026-12-22");
    assert_eq!(said(&state, "lab", What::Hands).0, 1);
    assert_eq!(fact(&state, "lab", What::Direction), None);
    assert_eq!(said(&state, "lab", What::Unnamed), (1, Some("a part that is not there yet")), "author-waits: kind missing");
    assert_eq!(fact(&state, "lab", What::Elsewhere), None);
}

#[test]
fn a_wait_the_base_answers_but_not_among_the_authors_waits_on_something_else() {
    let state = read(Some("[]"));
    assert_eq!(said(&state, "lab", What::Waits), (0, None));
    assert_eq!(said(&state, "lab", What::Elsewhere), (2, Some("one moment of the author's hands")));
}

#[test]
fn a_wait_of_no_named_kind_is_never_said_to_be_nothing_on_the_author() {
    let state = read(Some(r#"[{"id":"surya-kept-words-when","kind":"missing","age_days":1,"text":"a part"}]"#));
    assert_eq!(fact(&state, "lab", What::Waits), None, "whether that wait is on the author is not known");
    assert_eq!(said(&state, "lab", What::Unnamed).0, 1);
}

#[test]
fn where_a_base_does_not_say_of_waits_they_are_not_said_to_be_of_no_kind_on_the_author() {
    let state = read(None);
    assert_eq!(said(&state, "lab", What::Unnamed).0, 2, "of no known kind: the base answers no author-waits");
    assert_eq!(fact(&state, "lab", What::Elsewhere), None);
}

#[test]
fn one_base_that_answers_does_not_speak_for_one_that_is_silent() {
    let silent = Answers { waits: None, ready: None, ..lab_answers(None) };
    let other = Answers {
        repo: "us/docs".into(),
        at: "1111111".into(),
        next: Some(serde_json::from_str(r#"[{"id":"x","status":"open","about":"lab","title":"t","waits":null}]"#).unwrap()),
        ready: Some(Vec::new()),
        waits: Some(Vec::new()),
    };
    let state = state(&things(), &[silent, other], &BTreeMap::new(), read_at());
    assert_eq!(fact(&state, "lab", What::Waits), None);
    assert_eq!(fact(&state, "lab", What::Next), None);
    assert!(place(&state, "lab").whole_home, "what is in progress was answered by its own base");
}

#[test]
fn an_item_about_a_thing_or_titled_by_it_is_that_things_own() {
    let state = read(Some(WAITS));
    assert_eq!(said(&state, "saw", What::Doing), (1, Some("The saw cuts faster")));
    assert_eq!(said(&state, "saw", What::Elsewhere), (1, Some("the owner of the shelf")));
    assert_eq!(said(&state, "plane", What::Next), (1, Some("plane: the sole is flat")));
    assert_eq!(place(&state, "saw").read_from, "us/lab at 7f7ee39; its commits");
}

#[test]
fn what_is_not_known_is_said_to_be_so() {
    let state = read(None);
    assert_eq!(fact(&state, "lab", What::Waits), None, "a base that does not answer for waits has no count of them");
    assert_eq!(place(&state, "lab").unknown, None);
    assert_eq!(place(&state, "edge").unknown.as_deref(), Some("no base of its own is read here"));
    assert_eq!(fact(&state, "edge", What::Doing), None);
    assert_eq!(place(&state, "edge").landed_week, None);
    assert_eq!(
        place(&state, "editor").unknown.as_deref(),
        Some("a fork: what lands in it is mostly its upstream's, and it has no base of its own")
    );
}

#[test]
fn what_landed_is_counted_by_the_day_and_the_week_and_the_latest_is_said_plainly() {
    let state = read(Some(WAITS));
    let lab = place(&state, "lab");
    assert_eq!((lab.landed_day, lab.landed_week), (Some(1), Some(2)));
    assert_eq!(said(&state, "lab", What::Landed), (1, Some("gathered reports use stand-ins before they are committed")));
    assert_eq!(place(&state, "saw").landed_week, Some(0));
    assert_eq!(fact(&state, "saw", What::Landed), None);
}

#[test]
fn words_that_may_be_private_are_counted_and_not_kept() {
    let mut answers = lab_answers(Some(WAITS));
    answers.next.as_mut().unwrap()[0].title = "~/Projects/us holds clones only".into();
    let state = state(&things(), &[answers], &BTreeMap::new(), read_at());
    assert_eq!(said(&state, "lab", What::Doing), (1, None));
}
