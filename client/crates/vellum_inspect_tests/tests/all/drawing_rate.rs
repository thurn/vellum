//! A client's frame is a function of its clock and inputs (docs/vellum-3d.md, "Determinism"):
//! drawn at every tick and twice at each instant, as a display draws it, or only at the check
//! times and once each, as the interface check pass draws it, a recording gives the same frame
//! at every check time (`Page::drawing_rate_differences`). The checks themselves cannot see
//! this property, since they read one frame per time, so it is held here. Each test below plays
//! a recording in which a frame drawn at fewer instants once differed.

use vellum_inspect::pages::Windows;
use vellum_inspect::runner;

/// Asserts that the test named `name` (a recording, a seat and a window, as `just client test
/// --list` prints it) draws the same frames at every rate.
fn same_frames_at_every_rate(prefix: &str, name: &str) {
    let tests = runner::tests(prefix, Windows::All).expect("the tests are listed");
    let test = tests
        .iter()
        .find(|test| test.name() == name)
        .unwrap_or_else(|| panic!("no test is named {name}"));
    let page = test.page().expect("the recording opens");
    let differences = page.drawing_rate_differences();
    assert!(
        differences.is_empty(),
        "{name} draws other frames when drawn only at its check times:\n{}",
        differences.join("\n")
    );
}

/// The step row read the turn before the table ended the script that changed it, and the
/// opponent's prompt marked its eligible cards only in the frame after its view played out.
#[test]
fn drawing_rate_differences_none_when_a_turn_step_changes() {
    same_frames_at_every_rate(
        "wizard-class/a-copy-of-wizard-class-can-start-its-own-levels-pass",
        "client:wizard-class/a-copy-of-wizard-class-can-start-its-own-levels-pass/opponent/1920x1080@1.5",
    );
}

/// The revealed cards' pill read the table's spans before the table opened the revealed span.
#[test]
fn drawing_rate_differences_none_when_a_card_is_revealed() {
    same_frames_at_every_rate(
        "verbs-reveal-theirs",
        "client:verbs-reveal-theirs/opponent/1920x1080@1.5",
    );
}

/// A script compiled over frames compiled a few more steps at each frame drawn, so a card's
/// `OVERLAPPED` mark, read from the script's end table, depended on how many were drawn.
#[test]
fn drawing_rate_differences_none_while_a_script_compiles_over_frames() {
    same_frames_at_every_rate(
        "abomination/blocked-by-a-green-creature-destroys-it-at-end-of-combat",
        "client:abomination/blocked-by-a-green-creature-destroys-it-at-end-of-combat/opponent/1920x1080@1.25",
    );
}
