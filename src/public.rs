//! What of a base's words may stand on the public page. Closed by default: a sentence that holds anything which may be a
//! person's name, a machine's address, path or key, or a session's name is not shown at all. What it cannot tell by shape
//! is a name written in small letters.

use std::collections::BTreeSet;

const LONGEST: usize = 160;

/// Capitalised words that never name a person: systems and tools, roles of ours, and words that only begin a sentence or a
/// clause. A sentence may hold no other capitalised word. One missing here withholds its sentence, which is the safe way to
/// be wrong.
const NO_PERSON: &[&str] = &[
    "A",
    "Actions",
    "After",
    "Agents",
    "Alpine",
    "An",
    "And",
    "Android",
    "Anthropic",
    "Apply",
    "Apps",
    "Arch",
    "Ask",
    "Assisted",
    "Atom",
    "Authored",
    "Automate",
    "Bases",
    "Before",
    "BindReadOnlyPaths",
    "Bluetooth",
    "Boot",
    "Brief",
    "Bring",
    "Build",
    "Bus",
    "By",
    "Call",
    "Camera",
    "Capture",
    "Captured",
    "Cargo",
    "Check",
    "Choose",
    "Claim",
    "Claude",
    "Clojure",
    "Co",
    "Coccinelle",
    "Code",
    "CodeLLDB",
    "Collaboration",
    "Composed",
    "Confirm",
    "Coordinator",
    "Count",
    "Cranelift",
    "Datalog",
    "DbGate",
    "Debian",
    "DebianOnMobile",
    "December",
    "Decide",
    "Decides",
    "Declare",
    "Deep",
    "Dependabot",
    "Derive",
    "Device",
    "Do",
    "Docker",
    "Docs",
    "Done",
    "DuckDB",
    "DynamicUser",
    "Each",
    "Emacs",
    "Enable",
    "Encode",
    "Every",
    "Everything",
    "ExtensionImages",
    "Fedora",
    "Fi",
    "Find",
    "Fingerprint",
    "Firefox",
    "First",
    "Flows",
    "For",
    "Full",
    "Gemini",
    "Get",
    "GitHub",
    "Gmail",
    "Go",
    "Google",
    "GrapheneOS",
    "Grow",
    "HALs",
    "Haptics",
    "Hardware",
    "Helix",
    "How",
    "In",
    "Inline",
    "Intel",
    "It",
    "Its",
    "Java",
    "KeePassDX",
    "Lab",
    "Landlock",
    "Later",
    "Linux",
    "Lisp",
    "Lisps",
    "Listening",
    "Look",
    "Make",
    "Makefile",
    "Markdown",
    "Measure",
    "ModemManager",
    "Move",
    "Much",
    "Name",
    "NetworkManager",
    "Next",
    "Nix",
    "No",
    "Not",
    "November",
    "Now",
    "Nura",
    "October",
    "Offer",
    "On",
    "One",
    "Only",
    "Open",
    "OpenRC",
    "Or",
    "Our",
    "Oxur",
    "PCIe",
    "Package",
    "Packing",
    "Parse",
    "Parts",
    "Patchwork",
    "Patrol",
    "Phosh",
    "Pilot",
    "Pixel",
    "Poco",
    "Port",
    "Practice",
    "Pre",
    "PreCompact",
    "Prebuilt",
    "Principles",
    "Probe",
    "Projects",
    "Propose",
    "Prove",
    "Proven",
    "Publish",
    "Python",
    "Qualcomm",
    "READMEs",
    "Racket",
    "Re",
    "Reach",
    "Read",
    "Rebase",
    "Record",
    "Refactor",
    "Renovate",
    "Reply",
    "Repology",
    "Research",
    "Retire",
    "Reviewers",
    "Rhizoid",
    "Role",
    "RootfsBoot",
    "Round",
    "Run",
    "Rung",
    "Running",
    "Runs",
    "Rust",
    "SIDs",
    "SLIMbus",
    "Sashiko",
    "Save",
    "Say",
    "Schema",
    "SchemaStore",
    "Scheme",
    "Scribble",
    "Sensors",
    "September",
    "Sessions",
    "Signed",
    "Sleep",
    "SmPL",
    "SoC",
    "Sound",
    "Source",
    "SourceFile",
    "Sphinx",
    "Start",
    "Steam",
    "Surya",
    "Syntax",
    "SyntaxEditor",
    "Take",
    "Test",
    "That",
    "The",
    "Then",
    "Things",
    "This",
    "Tombi",
    "ToolSearch",
    "Tools",
    "Top",
    "Topic",
    "Touch",
    "TrustZone",
    "Trustfall",
    "Try",
    "Two",
    "Type",
    "TypeScript",
    "Ubuntu",
    "Upstream",
    "Use",
    "VoLTE",
    "Waking",
    "Walleye",
    "Watch",
    "Wayland",
    "Weigh",
    "What",
    "When",
    "Where",
    "Whether",
    "Which",
    "Why",
    "Wi",
    "With",
    "Witnessed",
    "Xiaomi",
    "Zed",
];

/// The accounts the author keeps off the overview, each as the `mark` of its name: the page and its source do not name them.
const LEFT_OFF: [u64; 2] = [0x4f5d_2ce1_7b91_741a, 0xb5cc_e7c8_df79_2085];

/// The words as one line, cut when long; nothing when they may hold something private. `ours`: the capitalised names of
/// our own things, which are no persons either.
pub fn fit(text: &str, ours: &BTreeSet<String>) -> Option<String> {
    fit_without(text, ours, &LEFT_OFF)
}

/// `fit`, with the marks of the names that are left off.
pub fn fit_without(text: &str, ours: &BTreeSet<String>, left_off: &[u64]) -> Option<String> {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let private = pieces(&line).any(|piece| of_a_machine(piece) || of_a_session(piece))
        || pieces(&line).flat_map(|piece| piece.split('/')).any(|name| left_off.contains(&mark(name)))
        || holds_a_long_number(&line)
        || tells_a_secret(&line)
        || names_somebody(&line, ours);
    (!private && !line.is_empty()).then(|| cut(line))
}

/// A name's FNV-1a sum in small letters: enough to know it again, without writing it.
pub fn mark(name: &str) -> u64 {
    name.to_lowercase().bytes().fold(0xcbf2_9ce4_8422_2325, |sum, byte| (sum ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3))
}

/// The line cut wherever something may hide inside a word: `ip=...`, `(...)`, `[...]:22`, `b-x-y's`.
fn pieces(line: &str) -> impl Iterator<Item = &str> {
    line.split(|c: char| c.is_whitespace() || "=,;()[]<>{}\"'’*|`".contains(c))
        .map(|piece| piece.trim_end_matches(['.', ':', '?', '!']))
        .filter(|piece| !piece.is_empty())
}

/// An e-mail address, a path, an address on a network, a key, a device's serial.
fn of_a_machine(word: &str) -> bool {
    let path = (word.len() > 1 && word.starts_with(['/', '~']))
        || ["./", "../", "$HOME"].iter().any(|start| word.starts_with(start))
        || word.contains("/home/")
        || word.contains("/.")
        || (word.starts_with('.') && word.contains('/'));
    word.contains('@') || word.contains("://") || path || is_an_address(word) || is_a_key(word)
}

fn is_an_address(word: &str) -> bool {
    let host = word.split(['/', ':', '%']).next().unwrap_or(word);
    let dotted: Vec<&str> = host.split('.').collect();
    let ipv4 = dotted.len() == 4 && dotted.iter().all(|part| part.parse::<u8>().is_ok());
    let whole = word.split(['%', '/']).next().unwrap_or(word);
    let hex_and_colons = whole.matches(':').count() >= 2 && whole.chars().all(|c| c.is_ascii_hexdigit() || c == ':');
    let dashed: Vec<&str> = whole.split('-').collect();
    let mac = dashed.len() == 6 && dashed.iter().all(|part| part.len() == 2 && part.chars().all(|c| c.is_ascii_hexdigit()));
    let local = [".local", ".lan", ".home", ".internal", ".ts.net", ".home.arpa"].iter().any(|end| host.ends_with(end));
    ipv4 || hex_and_colons || mac || local
}

/// A key or a token by how it begins or by how mixed it is, and a device's serial.
fn is_a_key(word: &str) -> bool {
    let starts = ["ghp_", "gho_", "ghs_", "ghu_", "github_pat_", "sk-", "xoxb-", "AKIA"];
    let known = word.len() >= 16 && starts.iter().any(|start| word.starts_with(start));
    let base64 = word.len() >= 16 && word.starts_with("AAAA");
    let has = |is: fn(&char) -> bool| word.chars().any(|c| is(&c));
    let digits_and_capitals = has(char::is_ascii_digit) && has(char::is_ascii_uppercase);
    let mixed = word.len() >= 20
        && digits_and_capitals
        && has(char::is_ascii_lowercase)
        && word.chars().all(|c| c.is_ascii_alphanumeric() || "+/_".contains(c));
    let serial = word.len() >= 10 && digits_and_capitals && word.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    known || base64 || mixed || serial
}

/// A number long enough to be a telephone's or a device's, written together or in groups. A date is not one.
fn holds_a_long_number(line: &str) -> bool {
    if line.split(|c: char| !c.is_ascii_digit()).any(|digits| digits.len() >= 7) {
        return true;
    }
    let mut run = 0;
    line.split(' ').any(|word| {
        let grouped = !is_a_date(word) && word.chars().all(|c| c.is_ascii_digit() || "+-()".contains(c));
        run = if grouped { run + word.chars().filter(char::is_ascii_digit).count() } else { 0 };
        run >= 9
    })
}

fn is_a_date(word: &str) -> bool {
    word.split('-').map(str::len).eq([4, 2, 2])
}

/// A password, a token or a secret said with its value.
fn tells_a_secret(line: &str) -> bool {
    const SECRETS: [&str; 6] = ["password", "passwd", "passphrase", "token", "secret", "pin"];
    let words: Vec<String> = line.split(' ').map(str::to_lowercase).collect();
    words.iter().enumerate().any(|(at, word)| {
        let bare = word.trim_start_matches(['-', '(', '`', '"']);
        let next = words.get(at + 1);
        SECRETS.iter().filter_map(|name| bare.strip_prefix(name)).any(|after| {
            let given = after.starts_with([':', '=']) && (after.len() > 1 || next.is_some());
            given || (after.is_empty() && next.is_some_and(|next| next == "is"))
        })
    })
}

/// A session's title (ABBR--ROLE--DOMAIN--PURPOSE), its short name (lc-w-o) or its id.
fn of_a_session(word: &str) -> bool {
    word.split('/').any(|word| {
        let titled = word.match_indices("--").any(|(at, _)| word[..at].ends_with(|c: char| c.is_ascii_alphanumeric()));
        let parts: Vec<&str> = word.split('-').collect();
        let small =
            |part: &&str| (1..=5).contains(&part.len()) && part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
        let short =
            parts.len() >= 3 && ["b", "c", "k", "o", "r", "lc", "rl", "rc"].contains(&parts[0]) && parts.iter().all(small);
        let hex = |part: &str, long: usize| part.len() == long && part.chars().all(|c| c.is_ascii_hexdigit());
        let id = word.starts_with("local_")
            || parts.windows(5).any(|five| five.iter().zip([8, 4, 4, 4, 12]).all(|(part, long)| hex(part, long)));
        titled || short || id
    })
}

/// A capitalised word that is not known to name no person, two words all in capitals side by side, or letters of a script
/// that has no capitals to tell a name by.
fn names_somebody(line: &str, ours: &BTreeSet<String>) -> bool {
    let words: Vec<&str> = line
        .split(|c: char| !(c.is_alphabetic() || c == '\'' || c == '’'))
        .map(|word| {
            let owned = word.strip_suffix("'s").or_else(|| word.strip_suffix("’s"));
            owned.unwrap_or(word).trim_matches(['\'', '’'])
        })
        .filter(|word| !word.is_empty())
        .collect();
    let may_be_a_name = |word: &&str| {
        let capital = word.chars().next().is_some_and(char::is_uppercase) && word.chars().any(char::is_lowercase);
        let acronyms = word.strip_suffix('s').is_some_and(|stem| stem.len() >= 2 && stem.chars().all(char::is_uppercase));
        capital && !acronyms && !NO_PERSON.contains(word) && !ours.contains(*word)
    };
    let shouted = |word: &&str| word.chars().count() >= 3 && word.chars().all(char::is_uppercase);
    let uncased = |c: char| c.is_alphabetic() && !c.is_uppercase() && !c.is_lowercase();
    words.iter().any(may_be_a_name) || words.windows(2).any(|two| two.iter().all(shouted)) || line.chars().any(uncased)
}

fn cut(line: String) -> String {
    match line.char_indices().nth(LONGEST) {
        None => line,
        Some((end, _)) => format!("{} ...", &line[..line[..end].rfind(' ').unwrap_or(end)]),
    }
}
