//! The program's surface, declared once with argenv.

use argenv_resolve::{Arg, FromRaw, Input, Type};

#[derive(serde::Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "kebab-case")]
pub enum Command {
    Gather,
    Check,
}

impl Command {
    pub const TOKENS: &'static [&'static str] = &["gather", "check"];

    pub const INPUT: Input<Command> = Input {
        key: "command",
        ty: Type::Enum,
        allowed: Self::TOKENS,
        required: true,
        arg: Some(Arg::positional(0)),
        summary: "What to do, in the overview's folder: gather writes what the homes say into data/seen_*.json; check changes nothing and fails when a public repository is on no page, a home is gone, or a home now says something else.",
        ..Input::EMPTY
    };
}

impl FromRaw for Command {
    fn from_raw(raw: &str) -> Option<Command> {
        match raw.trim() {
            "gather" => Some(Command::Gather),
            "check" => Some(Command::Check),
            _ => None,
        }
    }
}
