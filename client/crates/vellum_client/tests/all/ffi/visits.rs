//! A roll to visit Attractions in the client the installed app starts.

use super::{app::TestApp, folder};

/// The layout checks cannot tell which die an option stands for. Two dice are rolled, and only
/// the one that is kept is announced once the player has picked the other.
#[test]
fn the_player_ignores_a_die_and_the_kept_one_is_shown() {
    let mut app = TestApp::replay(&folder("ffi-visits"), "attraction-visits");
    app.wait_for("both dice", |app| app.can_press("1") && app.can_press("6"));
    assert!(!app.shows("Rolled 6 (d6)"));
    app.click("1");
    app.wait_for("the kept die", |app| app.shows("Rolled 6 (d6)"));
    assert!(!app.can_press("1") && !app.can_press("6"));
}
