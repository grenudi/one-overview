//! overview: keeps this map true to the homes it points to.
//!
//!   overview gather   reads every thing's line and relations from its home and writes data/seen_*.json
//!   overview check    says what the overview misses, and fails when it misses anything

use std::path::Path;
use std::process::ExitCode;

use anyhow::Result;
use argenv_resolve::{InputResolveExt, OnProblems, contract};

use overview::{base::Base, contract::Command, findings, github, homes, sites};

contract! {
    COMMAND: Command = Command::INPUT;
}

fn main() -> ExitCode {
    let resolved = Contract::parse_and_lint(OnProblems::FailOnError);
    let command = Contract::COMMAND.get_from(&resolved).expect("a required input is there once the invocation is linted");
    let done = match command {
        Command::Gather => gather(Path::new(".")),
        Command::Check => check(Path::new(".")),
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
