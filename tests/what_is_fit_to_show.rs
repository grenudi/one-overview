//! The page is public: words read from a base stand on it only when they hold nothing that may be private. The sentences
//! are the shapes our bases really hold, with every name, address and path a stand-in.

use std::collections::BTreeSet;

use overview::public::{fit, mark};

fn shown(words: &str) -> Option<String> {
    fit(words, &BTreeSet::from(["Saw".to_owned()]))
}

#[test]
fn a_sentence_about_our_things_stands_as_it_is() {
    for words in [
        "surya's Debian root knows the time, so its health reports carry the right date",
        "one moment of the author's hands, for three things together: the SIM in, a cable in the headphone jack",
        "lpoco host quiet now --until TIME: holds the host's user timers for a quiet window",
        "The Pixel 2's card read on mainline: version 3.1.0, six LUNs",
        "Saw takes the release that moves osfact's commands",
        "Round 3 toward buttery smooth: under our real builds (docker, cargo)",
    ] {
        assert_eq!(shown(words).as_deref(), Some(words));
    }
}

#[test]
fn a_persons_name_is_withheld() {
    for words in [
        "Build the TAS2557 series on walleye from Somebody's v3",
        "the binding carries maintainers: Ada Lovelace",
        "Reply to Grace about the driver",
        "Ada Lovelace asks for a smaller series",
        "Somebody's patches on our kernel",
    ] {
        assert_eq!(shown(words), None, "{words}");
    }
}

#[test]
fn an_address_a_path_or_a_key_of_a_machine_is_withheld() {
    for words in [
        "the maintainers line carries <ada@example.org>",
        "~/Projects/example holds clones only",
        "Retire the host's /home/ada/.local/bin/saw",
        "a prune bound on ~/.cache/rust-script",
        "chmod 600 $HOME/.cargo/credentials.toml",
        "the router at 192.168.10.1 answers",
        "usb0 gets aa:bb:cc:dd:ee:ff",
        "the phone nas.local answers",
        "see http://printer/admin for the state",
        "call +41441234567 back",
        "flashed on serial FA79X1A02137",
    ] {
        assert_eq!(shown(words), None, "{words}");
    }
}

#[test]
fn a_sessions_name_is_withheld() {
    for words in [
        "passed the slot to b-lt-o",
        "ask b-zz-rel--builder--saw--release",
        "waits on local_0f3a9c1b-6d4a-4c1e-9a2b-1c9d8e7f6a5b",
        "the session 0f3a9c1b-6d4a-4c1e-9a2b-1c9d8e7f6a5b keeps it",
        "lc-w-o holds the lease",
    ] {
        assert_eq!(shown(words), None, "{words}");
    }
}

#[test]
fn a_name_however_it_is_written_or_wherever_it_stands_is_withheld() {
    for words in [
        "Grace asks for a smaller series",
        "Grace, the reviewer, asks for v4",
        "Smith J. reviews the patch",
        "ADA LOVELACE is the maintainer",
        "the patch McKenzie sent",
        "the patch O'Brien sent",
        "the reviewer is 王小明",
    ] {
        assert_eq!(shown(words), None, "{words}");
    }
}

#[test]
fn what_hides_inside_a_word_is_withheld_too() {
    for words in [
        "ip=192.168.10.1 answers",
        "set PATH=/root/.ssh/id_x first",
        "run with --file=/srv/keys/x",
        "the key in .ssh/id_x",
        "ssh fe80::a1b2:c3ff:fed4:e5f6%usb0",
        "see [fe80::a1b2:c3ff:fed4:e5f6]:22",
        "the card aa-bb-cc-dd-ee-ff",
        "reach pixel.tail1a2b3.ts.net now",
        "reach box.internal now",
        "reach box.local:8080 now",
        "call +41 44 123 45 67 back",
        "flashed on serial=FA79X1A02137",
        "push with ghp_abcdefghij0123456789",
        "add ssh-ed25519 AAAAC3NzaC1lZDI1NTE5 to the phone",
        "the password is hunter2",
        "set token: hunter2 there",
        "b-lt-o's queue is full",
        "the lease of lc-w-o's keeper",
        "lc-w-o/lc-w-c hand over",
        "ask *c-t-o* first",
        "id=0f3a9c1b-6d4a-4c1e-9a2b-1c9d8e7f6a5b keeps it",
    ] {
        assert_eq!(shown(words), None, "{words}");
    }
}

#[test]
fn an_account_left_off_the_overview_is_withheld_by_its_mark() {
    // the mark of "saw-mill-co", a stand-in: the accounts left off are held as marks, not named
    let left_off = [mark("saw-mill-co")];
    let ours = BTreeSet::new();
    for words in ["the Saw-Mill-Co account keeps it", "see saw-mill-co/blade for it"] {
        assert_eq!(overview::public::fit_without(words, &ours, &left_off), None, "{words}");
    }
    assert!(overview::public::fit_without("the saw mill keeps it", &ours, &left_off).is_some());
}

#[test]
fn a_long_sentence_is_cut_at_a_word() {
    let long = "a root that starts ".repeat(20);
    let cut = shown(&long).unwrap();
    assert!(cut.len() <= 164 && cut.ends_with(" ...") && long.starts_with(cut.trim_end_matches(" ...")), "{cut}");
}
