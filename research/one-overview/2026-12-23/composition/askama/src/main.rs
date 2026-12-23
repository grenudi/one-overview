//! The trial of the same group page in Rust: askama checks the template's names when it compiles.
use askama::Template;
use serde::{Deserialize, de::DeserializeOwned};

#[derive(Deserialize)]
struct Thing { id: String, line: String, sort: String, home: String }
#[derive(Deserialize)]
struct Tie { from: String, says: String, to: String }
#[derive(Deserialize)]
struct Member { id: String, title: String, line: String, thing: String, own: bool }

#[derive(Template)]
#[template(path = "group.md", escape = "none")]
struct Group<'a> { id: &'a str, title: &'a str, line: &'a str, things: Vec<&'a Thing>, all_ties: &'a [Tie] }

impl Group<'_> {
    fn ties(&self, thing: &&Thing) -> String {
        let mine = self.all_ties.iter().filter(|tie| tie.from == thing.id);
        mine.map(|tie| format!("{} {}", tie.says, tie.to)).collect::<Vec<_>>().join("; ")
    }
}

fn rows<T: DeserializeOwned>(query: &str) -> Vec<T> {
    let out = std::process::Command::new("tad").args(["q", query, "--format", "json"]).output().expect("tad runs");
    serde_json::from_slice(&out.stdout).expect("the rows have every field")
}

fn main() {
    let (things, ties, members): (Vec<Thing>, Vec<Tie>, Vec<Member>) = (rows("web-things"), rows("web-relations"), rows("web-clusters"));
    let wanted = std::env::args().nth(1).expect("a group");
    let mine: Vec<&Member> = members.iter().filter(|m| m.id == wanted && m.own).collect();
    let things = mine.iter().map(|m| things.iter().find(|t| t.id == m.thing).expect("a thing of that name")).collect();
    let page = Group { id: &mine[0].id, title: &mine[0].title, line: &mine[0].line, things, all_ties: &ties };
    print!("{}", page.render().expect("the page renders"));
}
