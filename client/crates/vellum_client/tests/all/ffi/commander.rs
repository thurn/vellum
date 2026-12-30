//! The installed host's commander color choice, driven through its native frame and input API.

use super::app::TestApp;

#[test]
fn the_installed_client_names_the_commander_and_takes_its_color() {
    let dir = tempfile::tempdir().expect("a temporary app directory");
    let mut app = TestApp::replay(dir.path(), "opening-commander-color");
    app.wait_for("the commander color picker", |app| app.can_press("Red"));
    assert!(app.shows("Choose a color for Clara Oswald."));
    for color in ["White", "Blue", "Black", "Red", "Green"] {
        assert!(app.can_press(color), "{color} is available");
    }
    assert!(!app.can_press("Cancel"));
    assert!(!app.can_press("Decline"));
    // The recorded session accepts only a press on Red and then deals the opening hand.
    app.click("Red");
    app.wait_for("the opening hand", |app| app.can_press("Keep 7"));
    assert!(!app.shows("Choose a color for Clara Oswald."));
}
