//! Attractions opened and put aside in the client the installed app starts.

use super::{app::TestApp, folder};

/// The recorded engine game leaves one card in the player's Attraction deck and two in the
/// opponent's. Neither deck's cards are in the views, so the client must draw them from the count.
#[test]
fn the_installed_client_shows_both_attraction_decks_and_the_opened_cards() {
    let mut app = TestApp::replay(&folder("ffi-attraction-opens"), "attraction-opens");
    let decks = |app: &TestApp| {
        (app.names().iter())
            .filter(|name| *name == "Attraction deck")
            .count()
    };
    app.wait_for("the first opened Attraction", |app| {
        app.shows("Information Booth")
    });
    assert_eq!(decks(&app), 2);
    app.wait_for("Deadbeat Attendant on the table", |app| {
        app.shows("Deadbeat Attendant")
    });
    app.wait_for("the third Attraction", |app| {
        (app.names().iter())
            .filter(|name| *name == "Information Booth")
            .count()
            == 3
    });
    assert_eq!(decks(&app), 2);
    assert!(!app.shows("Junkyard"));
}

/// The opponent's Attraction is stolen and sacrificed, and the player's is destroyed. Each goes to
/// its owner's junkyard, and an ordinary artifact destroyed between them to a graveyard.
#[test]
fn the_installed_client_puts_each_attraction_in_its_owners_junkyard() {
    let mut app = TestApp::replay(&folder("ffi-attraction-junkyard"), "attraction-junkyard");
    let junkyards = |app: &TestApp| {
        (app.names().iter())
            .filter(|name| *name == "Junkyard")
            .count()
    };
    app.wait_for("the opponent's junkyard", |app| junkyards(app) == 1);
    assert!(!app.shows("Opponent's graveyard"));
    app.wait_for("the opponent's graveyard", |app| {
        app.shows("Opponent's graveyard")
    });
    app.wait_for("the player's junkyard", |app| junkyards(app) == 2);
}
