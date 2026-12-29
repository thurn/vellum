//! A venture's choosers show dungeon cards, played from the views that bug reports saved:
//! "Choose a dungeon" draws a card in each dungeon's option, and "Choose a room" draws the
//! dungeon's card in each room's option, with the room's name over it. Before, each option was a
//! dim oval of words.
//!
//! The generic checks cannot tell this apart: a chooser's options that are only words, such as
//! learn's actions, rightly draw no card, and the frame does not say which options stand for a
//! card.

use app_client::driver::{Page, Recording};
use game_probe::story::{Body, Story};
use kit_base::tokens::color;
use kit_frame::frame::{Frame, Role};
use kit_scene::hit::bounds;
use vellum_protocol::protocol::Side;

/// Each legal option shows a card with the same cyan outline as a spell's available modes.
/// The gold outline inside a dungeon card identifies the room that option leads to.
fn outlined_options(frame: &Frame) -> Vec<&str> {
    let faces: Vec<_> = (frame.resolved.iter())
        .enumerate()
        .filter(|(_, element)| element.opacity > 0.0 && frame.name(element.name) == "face")
        .map(|(index, element)| (index, bounds(element)))
        .collect();
    let modes = (frame.resolved.iter())
        .find(|element| frame.name(element.name) == "modes")
        .map(bounds)
        .expect("the chooser is open");
    (frame.resolved.iter())
        .filter(|element| element.role == Role::Button && element.opacity > 0.0)
        .filter(|element| modes.encloses(bounds(element), 0.5))
        .map(|element| {
            let at = bounds(element);
            let name = frame.name(element.name);
            let (index, _) = faces
                .iter()
                .find(|(_, face)| at.encloses(*face, 0.5))
                .unwrap_or_else(|| panic!("{name} has no card face"));
            let border = frame
                .looks
                .elements
                .iter()
                .find(|look| look.element as usize == *index)
                .and_then(|look| look.border)
                .unwrap_or_else(|| panic!("{name} has no outline"));
            assert_eq!(border.color, [color::CYAN; 4], "{name}");
            assert!(border.width.iter().all(|width| *width > 0.0), "{name}");
            name
        })
        .collect()
}

/// Plays the capture story `source` until it comes to rest, and runs `check` on its last
/// frame. The capture's card records hold the dungeons, so their faces are known.
fn at_rest(source: &str, story: &str, check: impl FnOnce(&Frame)) {
    let Body::Capture { capture, .. } = Story::parse(source).expect("the story parses").body else {
        panic!("{story} is a capture story");
    };
    let size = kit_ui::input::Size {
        width: 1728.0,
        height: 1117.0,
    };
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(capture.messages).into(),
        Side::YOU,
        size,
    )
    .expect("the views can be read")
    .named(story);
    page.set_looking(true);
    page.still();
    check(page.frame());
}

#[test]
fn choose_a_dungeon_shows_each_dungeons_card() {
    at_rest(
        include_str!("../../../game_table/stories/dungeon-chooser-shows-cards.story"),
        "dungeon-chooser-shows-cards",
        |frame| {
            assert_eq!(
                outlined_options(frame),
                vec![
                    "Lost Mine of Phandelver (4 rooms)",
                    "Dungeon of the Mad Mage (7 rooms)",
                    "Tomb of Annihilation (3–4 rooms)",
                ]
            );
        },
    );
}

#[test]
fn choose_a_room_shows_the_dungeons_card_under_each_rooms_name() {
    at_rest(
        include_str!("../../../game_table/stories/room-chooser-shows-dungeon-card.story"),
        "room-chooser-shows-dungeon-card",
        |frame| {
            let options = outlined_options(frame);
            assert_eq!(options.len(), 2, "{options:?}");
            for room in ["Goblin Lair", "Mine Tunnels"] {
                assert!(
                    (frame.resolved.iter()).any(|element| frame.name(element.name) == room),
                    "the chooser writes {room} over its card"
                );
            }
        },
    );
}
