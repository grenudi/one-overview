//! Where each place stands now: what is in progress there, what waits and on whom, what comes next and what landed. Pure:
//! what the bases answered and what landed in the homes go in, rows come out. Each thing on the overview is a place.

use std::collections::{BTreeMap, BTreeSet};

use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};

use crate::base::Thing;
use crate::public::fit;

/// An item of work not done, as `tad q next` answers it.
#[derive(Deserialize, Clone, Debug)]
pub struct Work {
    pub id: String,
    pub status: String,
    pub title: String,
    pub about: Option<String>,
    pub waits: Option<String>,
}

/// An item that may be taken now, in the queue's order, as `tad q ready --show ready` answers it.
#[derive(Deserialize, Clone, Debug)]
pub struct Pick {
    pub id: String,
}

/// A wait and its kind, as `tad q author-waits` answers it.
#[derive(Deserialize, Clone, Debug)]
pub struct AuthorWait {
    pub id: String,
    pub kind: String,
    pub age_days: i64,
    pub text: String,
}

/// What one base answered; None where it does not answer that question.
#[derive(Clone, Debug)]
pub struct Answers {
    pub repo: String,
    /// The commit it was asked at.
    pub at: String,
    pub next: Option<Vec<Work>>,
    pub ready: Option<Vec<Pick>>,
    pub waits: Option<Vec<AuthorWait>>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Landing {
    pub at: Timestamp,
    pub subject: String,
}

/// What landed in a thing's home in the last week, the latest first. A fork's commits are mostly its upstream's.
#[derive(Clone, Debug)]
pub enum Landed {
    Since(Vec<Landing>),
    Fork,
}

#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
pub struct Place {
    pub thing: String,
    pub read_at: String,
    pub read_from: String,
    /// Whether what is said of its work is all there is: it is a whole repository whose base answered. Else only what
    /// names it is said.
    pub whole_home: bool,
    /// Why nothing is known of its work, when nothing is.
    pub unknown: Option<String>,
    pub landed_day: Option<u32>,
    pub landed_week: Option<u32>,
}

#[derive(Serialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum What {
    Doing,
    /// All that waits on the author; then one for each kind of wait.
    Waits,
    Hands,
    Money,
    Post,
    Direction,
    /// What waits with no kind of wait named: whether on the author is not known.
    Unnamed,
    /// What waits on something else than the author.
    Elsewhere,
    Next,
    Landed,
}

#[derive(Serialize, Clone, PartialEq, Eq, Debug)]
pub struct Fact {
    pub thing: String,
    pub what: What,
    pub count: u32,
    /// The words of one of them, when they may be shown.
    pub says: Option<String>,
    pub day: Option<Date>,
}

#[derive(Default, Debug)]
pub struct State {
    pub places: Vec<Place>,
    pub facts: Vec<Fact>,
}

pub fn state(things: &[Thing], answers: &[Answers], landed: &BTreeMap<String, Landed>, at: Timestamp) -> State {
    let reading = Reading { things, answers, at, ours: things.iter().map(|thing| capitalised(&thing.id)).collect() };
    let mut ordered: Vec<&Thing> = things.iter().collect();
    ordered.sort_by(|a, b| a.id.cmp(&b.id));
    let mut state = State::default();
    for thing in ordered {
        let items = reading.items_of(&thing.id);
        let bases = reading.bases_of(thing, &items);
        let landed = landed.get(&thing.id);
        let mut facts = Vec::new();
        if !bases.is_empty() {
            facts.extend(reading.doing(thing, &bases, &items));
            facts.extend(reading.waits(thing, &bases, &items));
            facts.extend(reading.next(thing, &bases, &items));
        }
        facts.extend(reading.latest(landed));
        state.places.push(reading.place(thing, &bases, landed));
        state.facts.extend(facts.into_iter().map(|(what, count, says, day)| Fact {
            thing: thing.id.clone(),
            what,
            count,
            says,
            day,
        }));
    }
    state
}

const DAY: i64 = 24;
const WEEK: i64 = 7 * DAY;

/// A fact before it is said of whom.
type Found = (What, u32, Option<String>, Option<Date>);

/// An item and the base that holds it.
type Item<'answers> = (&'answers Answers, &'answers Work);

/// The kinds of wait on the author, as the bases name them.
const KINDS: [(&str, What); 4] =
    [("hands", What::Hands), ("money", What::Money), ("post", What::Post), ("direction", What::Direction)];

/// On whom an item that waits does so.
enum Waiting<'answers> {
    Author(&'answers AuthorWait, What),
    Unnamed,
    Elsewhere,
}

/// On whom an item waits, by its base's `author-waits`: that lists what waits on the author and what has no kind named, so
/// a wait it leaves out is on something else. None: it does not wait.
fn waiting<'answers>((base, work): Item<'answers>) -> Option<Waiting<'answers>> {
    let listed = base.waits.iter().flatten().find(|wait| wait.id == work.id);
    if listed.is_none() && work.waits.is_none() {
        return None;
    }
    let kind = |wait: &AuthorWait| KINDS.iter().find(|(name, _)| *name == wait.kind).map(|(_, what)| *what);
    Some(match listed {
        Some(wait) => kind(wait).map_or(Waiting::Unnamed, |what| Waiting::Author(wait, what)),
        None if base.waits.is_some() => Waiting::Elsewhere,
        None => Waiting::Unnamed,
    })
}

struct Reading<'all> {
    things: &'all [Thing],
    answers: &'all [Answers],
    at: Timestamp,
    ours: BTreeSet<String>,
}

impl<'all> Reading<'all> {
    fn fit(&self, words: &str) -> Option<String> {
        fit(words, &self.ours)
    }

    /// Whose an item is: the thing it is about, else the thing its title names first, else the thing that is the whole
    /// repository of its base.
    fn owner(&self, work: &Work, repo: &str) -> Option<&'all str> {
        let about = self.things.iter().find(|thing| work.about.as_deref() == Some(thing.id.as_str()));
        let titled = |thing: &&Thing| {
            [thing.id.clone(), thing.id.replace('-', " ")]
                .iter()
                .any(|name| work.title.strip_prefix(name.as_str()).is_some_and(|rest| rest.starts_with([':', ' '])))
        };
        let named = || self.things.iter().filter(titled).max_by_key(|thing| thing.id.len());
        let whole = || self.things.iter().find(|thing| thing.repo == repo && thing.path.is_none());
        about.or_else(named).or_else(whole).map(|thing| thing.id.as_str())
    }

    fn items_of(&self, thing: &str) -> Vec<Item<'all>> {
        let all = self.answers.iter().flat_map(|base| base.next.iter().flatten().map(move |work| (base, work)));
        all.filter(|(base, work)| self.owner(work, &base.repo) == Some(thing)).collect()
    }

    /// The bases that say something of a thing's work: its own home's, and each that holds an item of it.
    fn bases_of(&self, thing: &Thing, items: &[Item<'all>]) -> Vec<&'all Answers> {
        let own = self.answers.iter().filter(|base| base.repo == thing.repo && base.next.is_some());
        let mut bases: Vec<&Answers> = own.collect();
        for (base, _) in items {
            if !bases.iter().any(|known| known.repo == base.repo) {
                bases.push(base);
            }
        }
        bases
    }

    fn home(&self, thing: &Thing) -> Option<&'all Answers> {
        self.answers.iter().find(|base| base.repo == thing.repo)
    }

    /// Whether a question was answered by every base that speaks of the thing, its home's own among them: only then is
    /// "none" true.
    fn heard(&self, thing: &Thing, bases: &[&Answers], answered: fn(&Answers) -> bool) -> bool {
        bases.iter().copied().chain(self.home(thing)).all(answered)
    }

    fn doing(&self, thing: &Thing, bases: &[&Answers], items: &[Item]) -> Option<Found> {
        let going: Vec<&Work> = items.iter().map(|(_, work)| *work).filter(|work| work.status == "in-progress").collect();
        let says = going.first().and_then(|work| self.fit(&work.title));
        (!going.is_empty() || self.heard(thing, bases, |base| base.next.is_some()))
            .then(|| (What::Doing, count(going.len()), says, None))
    }

    fn waits(&self, thing: &Thing, bases: &[&Answers], items: &[Item<'all>]) -> Vec<Found> {
        let mut on_him: Vec<(&AuthorWait, What)> = Vec::new();
        let (mut unnamed, mut elsewhere) = (Vec::new(), Vec::new());
        for &(base, work) in items {
            match waiting((base, work)) {
                Some(Waiting::Author(wait, what)) => on_him.push((wait, what)),
                Some(Waiting::Unnamed) => unnamed.push(work),
                Some(Waiting::Elsewhere) => elsewhere.push(work),
                None => {}
            }
        }
        let mut found = Vec::new();
        if !on_him.is_empty() || (unnamed.is_empty() && self.heard(thing, bases, |base| base.waits.is_some())) {
            let longest = on_him.iter().map(|(wait, _)| *wait).max_by_key(|wait| wait.age_days);
            let since = longest.and_then(|wait| {
                let day = self.at.to_zoned(TimeZone::UTC).date();
                day.checked_sub(SignedDuration::from_hours(24 * wait.age_days)).ok()
            });
            found.push((What::Waits, count(on_him.len()), longest.and_then(|wait| self.fit(&wait.text)), since));
            for (_, what) in KINDS {
                let of_kind = on_him.iter().filter(|(_, kind)| *kind == what).count();
                if of_kind > 0 {
                    found.push((what, count(of_kind), None, None));
                }
            }
        }
        for (what, rest) in [(What::Unnamed, unnamed), (What::Elsewhere, elsewhere)] {
            if !rest.is_empty() {
                let says = rest.iter().find_map(|work| work.waits.as_deref()).and_then(|words| self.fit(words));
                found.push((what, count(rest.len()), says, None));
            }
        }
        found
    }

    fn next(&self, thing: &Thing, bases: &[&Answers], items: &[Item]) -> Option<Found> {
        let picks: Vec<&Work> = bases
            .iter()
            .flat_map(|base| base.ready.iter().flatten().map(move |pick| (*base, pick)))
            .filter_map(|(base, pick)| items.iter().find(|(of, work)| of.repo == base.repo && work.id == pick.id))
            .map(|(_, work)| *work)
            .filter(|work| work.status != "in-progress")
            .collect();
        let says = picks.first().and_then(|work| self.fit(&work.title));
        (!picks.is_empty() || self.heard(thing, bases, |base| base.ready.is_some()))
            .then(|| (What::Next, count(picks.len()), says, None))
    }

    /// What landed in the last so many hours; nothing where the commits say nothing of the thing.
    fn within(&self, landed: Option<&'all Landed>, hours: i64) -> Option<Vec<&'all Landing>> {
        let Some(Landed::Since(landings)) = landed else { return None };
        let from = self.at - SignedDuration::from_hours(hours);
        Some(landings.iter().filter(|landing| landing.at >= from).collect())
    }

    /// The latest commit of the week that says something: a release's own says only that there was one.
    fn latest(&self, landed: Option<&'all Landed>) -> Option<Found> {
        let tells = |landing: &&Landing| !plain(&landing.subject).starts_with("release");
        let latest = self.within(landed, WEEK)?.into_iter().filter(tells).max_by_key(|landing| landing.at)?;
        let day = latest.at.to_zoned(TimeZone::UTC).date();
        Some((What::Landed, 1, self.fit(plain(&latest.subject)), Some(day)))
    }

    fn place(&self, thing: &Thing, bases: &[&Answers], landed: Option<&'all Landed>) -> Place {
        let day = self.within(landed, DAY).map(|landings| count(landings.len()));
        let week = self.within(landed, WEEK).map(|landings| count(landings.len()));
        let asked = bases.iter().map(|base| format!("{} at {}", base.repo, base.at));
        let mut read_from = asked.collect::<Vec<_>>();
        read_from.extend(week.map(|_| "its commits".to_owned()));
        let own = self.home(thing);
        let unknown = bases.is_empty().then(|| {
            match landed {
                Some(Landed::Fork) => "a fork: what lands in it is mostly its upstream's, and it has no base of its own",
                _ if own.is_some() => "its base does not answer the question of what is next",
                _ => "no base of its own is read here",
            }
            .to_owned()
        });
        Place {
            thing: thing.id.clone(),
            read_at: self.at.to_string(),
            read_from: if read_from.is_empty() { "nothing".to_owned() } else { read_from.join("; ") },
            whole_home: thing.path.is_none() && own.is_some_and(|base| base.next.is_some()),
            unknown,
            landed_day: day,
            landed_week: week,
        }
    }
}

fn count(many: usize) -> u32 {
    u32::try_from(many).unwrap_or(u32::MAX)
}

fn capitalised(name: &str) -> String {
    let mut letters = name.chars();
    letters.next().map(|first| first.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

/// A commit's subject without its kind (`feat(root): `) and its pull request's number.
fn plain(subject: &str) -> &str {
    let said = subject.split_once(": ").filter(|(kind, _)| {
        let word = kind.split(['(', '!']).next().unwrap_or(kind);
        !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase())
    });
    let said = said.map_or(subject, |(_, rest)| rest);
    said.rsplit_once(" (#").filter(|(_, number)| number.ends_with(')')).map_or(said, |(words, _)| words)
}
