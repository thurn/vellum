//! The prompt shape `Divide` on the shape recording (docs/vellum-3d.md, "The flat layer"): five
//! damage divided among three creatures, a share control over each. The test plays the
//! recording to the prompt, acts as the player did, and lets the driver answer each click with
//! the session's recorded reply, failing the test on any click the player did not make.

use std::str::FromStr;

use app_client::driver::{Duration, Moment, Page};
use kit_base::data::profiles::SizeClass;
use kit_probe::agent::{Fault, Rule};
use kit_ui::input::{Rect, Size};
use vellum_inspect::pages::page;
use vellum_protocol::protocol::Side;

const SIZE: Size = Size {
    width: 1600.0,
    height: 900.0,
};

/// The recipients, by slot, in the order the session gives their shares: the viewer's
/// Snapcaster Mage (#0) and the opponent's Elite Spellbinder (#259) and Trinket Mage (#263).
/// The prompt opens with one damage on each and two left to give out.
const RECIPIENTS: [u16; 3] = [0, 259, 263];

/// `shape-divide` played from the viewer's seat to its prompt, at rest, with the recorded
/// answer held back, so that the test answers it.
fn at_divide() -> Page {
    let mut page = page("shape-divide", Side::YOU, SizeClass::Regular, SIZE)
        .unwrap_or_else(|why| panic!("{why}"));
    page.set_reply_delay(1, Duration::from_millis(60_000));
    let moment = Moment::from_str("prompt:1").unwrap_or_else(|why| panic!("{why:?}"));
    page.seek(&moment).unwrap_or_else(|why| panic!("{why}"));
    page.step(Duration::from_millis(300));
    page
}

fn centre(rect: Rect) -> (f32, f32) {
    (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

/// The share `slot`'s control shows, read from its text.
fn share(page: &mut Page, slot: u16) -> String {
    let tree = page.tree();
    let line = tree
        .lines()
        .skip_while(|line| !line.contains(&format!("region \"share {slot}\"")))
        .find(|line| line.trim_start().starts_with("text "))
        .unwrap_or_else(|| panic!("no share over #{slot}:\n{tree}"));
    line.trim().split('"').nth(1).unwrap_or_default().to_owned()
}

#[test]
fn a_share_control_stands_over_each_recipient() {
    let mut page = at_divide();
    for slot in RECIPIENTS {
        let control = page.find(&format!("region \"share {slot}\"")).rect;
        let card = page.find(&format!("card #{slot}")).rect;
        assert!(
            control.x >= card.x && control.right() <= card.right(),
            "the share over #{slot} stays within the card's width: {control:?}, {card:?}"
        );
        assert!((centre(control).1 - centre(card).1).abs() < 1.0);
        assert_eq!(share(&mut page, slot), "1", "the least share on #{slot}");
    }
}

#[test]
fn the_buttons_adjust_the_first_recipients_share() {
    let mut page = at_divide();
    let more = "region \"share 0\" > button \"More\"";
    let less = "region \"share 0\" > button \"Less\"";
    // The driver checks each click against the recorded answer for Snapcaster Mage.
    page.press(more);
    page.step(Duration::from_millis(300));
    assert_eq!(share(&mut page, 0), "2", "the reply gives it two");
    page.find("text \"Distribute damage. (1)\"");

    page.press(more);
    page.step(Duration::from_millis(300));
    assert_eq!(share(&mut page, 0), "3", "the reply gives it three");
    assert!(!page.find(more).interactive, "all the damage is assigned");

    page.press(less);
    page.step(Duration::from_millis(300));
    assert_eq!(share(&mut page, 0), "2", "the reply takes one away");
}

#[test]
fn the_share_controls_overlap_nothing_and_can_be_pressed() {
    let mut page = at_divide();
    let faults: Vec<Fault> = (page.faults().into_iter())
        .filter(|fault| matches!(fault.rule, Rule::Overlap | Rule::Reachable))
        .collect();
    assert!(faults.is_empty(), "{faults:#?}");
    for slot in RECIPIENTS {
        let more = page.find(&format!("region \"share {slot}\" > button \"More\""));
        let less = page.find(&format!("region \"share {slot}\" > button \"Less\""));
        assert!(more.interactive, "More over #{slot} takes a press");
        assert!(!less.interactive, "#{slot} must keep at least one damage");
    }
}

/// The two phone captures straddle a tap on It That Heralds the End.
#[test]
fn combat_damage_explains_the_tap_and_previews_what_done_will_assign() {
    use kit_frame::frame::StateBits;
    use vellum_inspect::scene::Scene;

    let size = Size {
        width: 393.0,
        height: 852.0,
    };
    for (name, hint, disabled) in [
        (
            "tap",
            "Tap a highlighted creature to assign lethal damage.",
            true,
        ),
        (
            "selected",
            "Tap again to undo or choose Done to confirm.",
            false,
        ),
    ] {
        let Scene::Recording(mut page) = Scene::open(
            &format!("story/game_table/combat-damage-{name}"),
            Side::YOU,
            None,
            size,
            3.0,
        )
        .expect("the phone capture opens") else {
            panic!("expected a recording");
        };
        page.find(&format!("text \"{hint}\""));
        assert_eq!(
            page.find("button \"Done\"").state.has(StateBits::DISABLED),
            disabled
        );
        for (slot, amount) in [(307, 0), (308, 4)] {
            let card = page.find(&format!("card #{slot}"));
            if !disabled {
                // The label is named for its recipient, since two may show the same amount.
                let label = page.find(&format!("region \"prompt\" > text \"{amount} (#{slot})\""));
                assert!(card.rect.contains(label.rect.centre()));
                assert!(!label.interactive);
            }
        }
    }
}
