//! The layout checks see clipped buttons, but cannot tell whether the host
//! offers a fresh attack after the last eligible creature joins a band.

use super::{app::TestApp, folder};

#[test]
fn joining_a_band_leaves_the_other_attacks_and_done() {
    let mut app = TestApp::replay(&folder("ffi-band"), "combat-band-legends");
    let start = "Start a band with Marhault Elsdragon";
    let join = "Attack with Ramses Overdark in Marhault Elsdragon’s band";
    let alone = "Attack with Grizzly Bears";
    app.wait_for("the green legend to lead", |app| app.can_press(start));
    assert!(!app.shows("Start a band with Ramses Overdark"));
    assert!(!app.shows("Brainstorm"));
    app.click(start);
    app.wait_for("the other legend to join", |app| app.can_press(join));
    assert!(app.can_press(alone));
    assert!(!app.shows("Attack with Grizzly Bears in Marhault Elsdragon’s band"));
    app.click(join);
    app.wait_for("only the Bears to remain", |app| {
        !app.shows(join) && app.can_press(alone) && app.can_press("Done")
    });
    assert!(!app.shows("No Attacks"));
    app.click("Done");
    app.wait_for("the blocker’s damage", |app| {
        app.shows("Assign Damage") && app.can_press("More")
    });
}
