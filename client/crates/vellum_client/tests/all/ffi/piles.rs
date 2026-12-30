//! Choosing one of two piles of permanents in the client the installed app starts.

use super::{app::TestApp, folder};

/// The recording accepts only the second pile, so this fails if the button under a pile answers
/// with the other one. Putting the browser aside must not answer at all.
#[test]
fn the_player_reads_what_a_pile_is_for_and_the_chosen_one_is_sacrificed() {
    let mut app = TestApp::replay(&folder("ffi-piles"), "choice-pile-sacrifice");
    app.wait_for("both piles", |app| {
        app.can_press("choose pile 1") && app.can_press("choose pile 2")
    });
    assert!(app.shows("Choose a pile to sacrifice."));
    assert!(!app.shows("Your graveyard"));
    app.click("View Battlefield");
    app.wait_for("the battlefield", |app| {
        app.can_press("View Browser") && !app.shows("choose pile 1")
    });
    app.click("View Browser");
    app.wait_for("the piles again", |app| app.can_press("choose pile 2"));
    app.click("choose pile 2");
    app.wait_for("the question to close", |app| {
        !app.shows("Choose a pile to sacrifice.")
    });
    app.wait_for("the second pile to be sacrificed", |app| {
        app.shows("Your graveyard")
    });
}
