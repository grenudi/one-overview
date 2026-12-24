//! overview: keeps this map true to the homes it points to.
//!
//!   overview gather   reads every thing's line and relations from its home and writes data/seen_*.json
//!   overview check    says what the overview misses, and fails when it misses anything
//!   overview now      asks each base what its place is doing and writes data/now_*.json

use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;
use argenv_resolve::{InputResolveExt, OnProblems, contract};

use overview::{base::Base, bases, contract::Command, findings, github, homes, now, sites};

contract! {
    COMMAND: Command = Command::INPUT;
}

fn main() -> ExitCode {
    let resolved = Contract::parse_and_lint(OnProblems::FailOnError);
    let command = Contract::COMMAND.get_from(&resolved).expect("a required input is there once the invocation is linted");
    let done = match command {
        Command::Gather => gather(Path::new(".")),
        Command::Check => check(Path::new(".")),
        Command::Now => read_now(Path::new(".")),
    };
    done.unwrap_or_else(|problem| {
        eprintln!("overview: {problem:#}");
        ExitCode::from(2)
    })
}

fn gather(root: &Path) -> Result<ExitCode> {
    let base = Base::read(root)?;
    let world = github::read_world(&base)?;
    let seen = homes::seen(&base, &world)?;
    seen.write(root, jiff::Zoned::now().date())?;
    println!("{} things and {} relations read from their homes", seen.things.len(), seen.relations.len());
    Ok(ExitCode::SUCCESS)
}

fn check(root: &Path) -> Result<ExitCode> {
    let base = Base::read(root)?;
    let world = github::read_world(&base)?;
    let now = homes::seen(&base, &world)?;
    let missed = findings::all(&base, &world, &now, &sites::silent(&now)?);
    for finding in &missed {
        println!("{finding}");
    }
    println!("{} public repositories read, {} findings", world.repositories.len(), missed.len());
    Ok(if missed.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

fn read_now(root: &Path) -> Result<ExitCode> {
    let base = Base::read(root)?;
    let public = github::public(&base.accounts)?;
    let at = jiff::Timestamp::from_second(jiff::Timestamp::now().as_second())?;
    let scratch = std::env::temp_dir().join(format!("overview-now-{}", std::process::id()));
    let answers = bases::answers(&github::own_homes(&base.things, &public), &scratch)?;
    let landed = github::landed(&base.things, &public, at - jiff::SignedDuration::from_hours(24 * 7))?;
    let state = now::state(&base.things, &answers, &landed, at);
    state.write(root)?;
    println!("{} places read, {} bases asked, {} facts", state.places.len(), answers.len(), state.facts.len());
    Ok(ExitCode::SUCCESS)
}
