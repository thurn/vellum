//! A hovered HUD button lights only itself, and only the primary one is violet, as the Enhanced
//! tier draws them over the table. A text tree cannot show either, so this test reads the
//! pixels of the two bug reports' captures.
//!
//! At the mulligan prompt, hovering the secondary Mulligan button filled it with the primary
//! Keep 7's violet, because the menu renderer gave every lit button the selection violet. At
//! Choose attackers, hovering the primary All Attack button tinted the secondary No Attacks
//! button above it, because the pointer's light reached every control near it.

use glam::Vec2;
use kit_base::atlas::Tier;
use kit_base::data::profiles::SizeClass;
use kit_frame::frame::StateBits;
use kit_ui::input::Size;
use vellum_host::{Headless, Scans};
use vellum_inspect::scene::Scene;
use vellum_protocol::protocol::Side;

const WINDOW: Size = Size {
    width: 1728.0,
    height: 1117.0,
};

/// The story played in Enhanced, with the pointer on `hovered` as the report's player had it.
fn open(story: &str, hovered: &str, scans: &Scans) -> Headless {
    let Scene::Recording(page) = Scene::open_in_tier(
        story,
        Side::YOU,
        Some(SizeClass::Regular),
        WINDOW,
        1.0,
        Tier::Enhanced,
    )
    .expect("a story") else {
        panic!("a table story opens as a page");
    };
    let mut head = Headless::new(*page, WINDOW.width, WINDOW.height, scans).expect("a GPU");
    head.page().hover(hovered);
    head.page().still();
    let index = head.page().find(hovered).index as usize;
    let frame = head.frame();
    let id = frame.resolved[index].id;
    let face = frame.menu_faces.iter().find(|face| face.id == id);
    assert!(
        face.is_some_and(|face| face.bare && face.state.has(StateBits::HOVERED)),
        "{hovered} is a lit face under the pointer"
    );
    head
}

/// The mean colour of the left quarter of `locator`'s face, between its label and its rim.
fn face(head: &mut Headless, locator: &str) -> [u8; 3] {
    let rect = head.page().find(locator).rect();
    mean(head, (rect.x + 8.0, rect.x + rect.width / 4.0), (rect.y + 12.0, rect.y + rect.height - 12.0))
}

/// The mean colour of `locator`'s whole face inside its rim, label included.
fn whole(head: &mut Headless, locator: &str) -> [u8; 3] {
    let rect = head.page().find(locator).rect();
    mean(head, (rect.x + 3.0, rect.x + rect.width - 3.0), (rect.y + 3.0, rect.y + rect.height - 3.0))
}

/// The mean colour of the pixels between `left` and `right` and between `top` and `bottom`.
fn mean(head: &mut Headless, (left, right): (f32, f32), (top, bottom): (f32, f32)) -> [u8; 3] {
    let pixels = head.pixels();
    let width = head.size().0;
    let mut sum = [0_u64; 3];
    let mut count = 0;
    for y in top as u32..bottom as u32 {
        for x in left as u32..right as u32 {
            let at = ((y * width + x) * 4) as usize;
            for (channel, total) in sum.iter_mut().enumerate() {
                *total += u64::from(pixels[at + channel]);
            }
            count += 1;
        }
    }
    sum.map(|total| u8::try_from(total / count).expect("a byte"))
}

/// The pointer far from the prompt, over the empty table.
fn away(head: &mut Headless) {
    head.page().move_to(Vec2::new(200.0, 560.0));
    head.page().still();
}

#[test]
fn a_hovered_secondary_button_turns_lighter_slate_not_the_primarys_violet() {
    let scans = Scans::app();
    let mut head = open(
        "story/game_table/secondary-hover-slate",
        r#"button "Mulligan""#,
        &scans,
    );
    let [red, green, blue] = face(&mut head, r#"button "Mulligan""#);
    let primary = face(&mut head, r#"button "Keep 7""#);
    away(&mut head);
    let rest = face(&mut head, r#"button "Mulligan""#);
    // Violet has more blue than green and far more red than slate does. Slate keeps green
    // above red, as at rest.
    assert!(
        green > red && blue > green && blue - red < 50,
        "the hovered Mulligan is {:?}, not slate",
        [red, green, blue]
    );
    assert!(
        primary[2] - primary[1] > 60,
        "Keep 7 keeps its violet: {primary:?}"
    );
    let brighter = |found: [u8; 3]| found.iter().map(|&c| u32::from(c)).sum::<u32>();
    assert!(
        brighter([red, green, blue]) > brighter(rest) + 30,
        "the hovered Mulligan {:?} is lighter than at rest {rest:?}",
        [red, green, blue]
    );
}

#[test]
fn hovering_the_primary_button_leaves_the_secondary_beside_it_at_rest() {
    let scans = Scans::app();
    let mut head = open(
        "story/game_table/primary-hover-keeps-neighbour",
        r#"button "All Attack""#,
        &scans,
    );
    let lit = whole(&mut head, r#"button "No Attacks""#);
    away(&mut head);
    let rest = whole(&mut head, r#"button "No Attacks""#);
    eprintln!("No Attacks lit {lit:?} rest {rest:?}");
    assert!(
        lit.iter().zip(rest).all(|(&a, b)| a.abs_diff(b) <= 2),
        "No Attacks is {lit:?} with the pointer on All Attack and {rest:?} without it"
    );
}
