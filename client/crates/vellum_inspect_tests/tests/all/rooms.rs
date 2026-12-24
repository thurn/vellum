//! The buttons that unlock a door, opened by a press on a Room. A recording keeps no moment with
//! them open, so no generic check meets them there.

use app_client::driver::Moment;
use kit_base::data::profiles::SizeClass;
use kit_ui::input::Size;
use vellum_inspect::pages;
use vellum_protocol::protocol::Side;

const ROOM: &str = "card \"Grand Entryway\"";

/// The buttons stand over the Room inside the window, with the table in view. A press on the
/// table away from them closes them and unlocks nothing.
#[test]
fn a_press_away_from_the_buttons_beside_a_room_closes_them() {
    let wide = Size {
        width: 1600.0,
        height: 900.0,
    };
    let small = pages::Windows::Class(SizeClass::Compact).windows()[0].size;
    for (class, size) in [(SizeClass::Regular, wide), (SizeClass::Compact, small)] {
        for (recording, names) in [
            ("room-one-door", &["Unlock"][..]),
            ("room-locked", &["Grand Entryway", "Elegant Rotunda"]),
        ] {
            let mut page = pages::page(recording, Side::YOU, class, size).unwrap();
            page.seek(&"prompt:1".parse::<Moment>().unwrap()).unwrap();
            page.still();
            page.press(ROOM);
            page.still();
            for name in names {
                let button = page.find(&format!("button \"{name}\"")).rect;
                let (left, right) = (button.x, button.x + button.width);
                assert!(
                    left >= 0.0 && right <= size.width,
                    "{name}: {left} to {right}"
                );
            }
            assert!(
                page.try_find("region \"shade\"").is_err(),
                "the table stays lit"
            );
            page.press("card \"Mountain\"");
            page.still();
            let tree = page.tree();
            for name in names {
                assert!(!tree.contains(&format!("button \"{name}\"")), "{tree}");
            }
            assert!(tree.contains("button \"Next\""), "{tree}");
            assert!(tree.contains("locked(\"Elegant Rotunda\")"), "{tree}");
        }
    }
}
