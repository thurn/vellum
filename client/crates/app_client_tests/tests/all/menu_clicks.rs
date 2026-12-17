//! Mouse clicks on the out-of-game menu's buttons, given as a macOS host gave them to a player
//! who found that clicking Constructed on the Single Player menu sometimes did nothing.
//!
//! The host reads the cursor's live position while a button is held. When the player released
//! and moved on at once, that read could reach the client before the release, which still
//! carried the press's position: the pointer seemed to leave the button and come back, and the
//! menu dropped the press. A frame check sees only one resolved frame, so these drive the press,
//! the moves and the release one at a time.

use app_client::Input;
use app_client::driver::{Duration, OPEN, Page, Recording};
use glam::Vec2;
use kit_ui::input::{Button, Input as Device, Modifiers, Pointer, PointerKind, PointerPhase, Size};
use vellum_messages::Msg;
use vellum_protocol::AgentView;
use vellum_protocol::ipc::{FixtureMessage, LIST_AGENTS};
use vellum_protocol::protocol::Side;

const CONSTRUCTED: &str = "button \"Constructed\"";
const SINGLE_PLAYER: &str = "button \"Single Player\"";

/// The main menu in the report's window, 1728 by 1117 points at scale 2.
fn home() -> Page {
    let messages = vec![
        FixtureMessage::response(
            LIST_AGENTS,
            &vec![AgentView {
                name: "random".to_owned(),
                title: Msg::literal("Random"),
                description: Msg::literal("Random player"),
            }],
        ),
        FixtureMessage::Event {
            event: OPEN.to_owned(),
            payload: "amethyst".into(),
        },
    ];
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        Size {
            width: 1728.0,
            height: 1117.0,
        },
    )
    .unwrap()
    .with_scale(2.0);
    page.still();
    page
}

fn single_player() -> Page {
    let mut page = home();
    page.press(SINGLE_PLAYER);
    page.still();
    page
}

fn center(page: &mut Page, locator: &str) -> (f32, f32) {
    let rect = page.find(locator).rect;
    (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0)
}

fn mouse(page: &mut Page, phase: PointerPhase, (x, y): (f32, f32)) {
    let button = if phase == PointerPhase::Move {
        Button::None
    } else {
        Button::Primary
    };
    page.give_input(Input::Device(Device::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase,
        position: Vec2::new(x, y),
        button,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    })));
}

/// One click as the report's frame log holds it: the press, the moves the host gave while it
/// was held, each to the cursor's live position, and the release at the press's own position.
fn click(page: &mut Page, at: (f32, f32), held_ms: u64, moves: &[(f32, f32)]) {
    mouse(page, PointerPhase::Move, at);
    mouse(page, PointerPhase::Down, at);
    page.step(Duration::from_millis(held_ms));
    for &to in moves {
        mouse(page, PointerPhase::Move, to);
    }
    mouse(page, PointerPhase::Up, at);
    page.still();
}

#[test]
fn a_click_on_constructed_opens_it_when_the_pointer_has_moved_on() {
    // The report's two Constructed clicks that did nothing. Before each release, the live
    // position had reached the Dandân button, or a point between it and Constructed.
    for (at, held, moved) in [
        ((846.0, 652.3), 992, (958.2, 548.7)),
        ((943.8, 642.7), 392, (959.4, 609.7)),
    ] {
        let mut page = single_player();
        let button = page.find(CONSTRUCTED).rect;
        assert!(button.y <= at.1 && at.1 <= button.y + button.height);
        click(&mut page, at, held, &[moved]);
        assert!(
            page.try_find(CONSTRUCTED).is_err(),
            "the click at {at:?} left the Single Player menu open"
        );
    }
}

#[test]
fn a_click_on_close_goes_back_when_the_pointer_has_moved_on() {
    // The report's two clicks on the Constructed screen's close button that did nothing,
    // moved so that each press lands on the middle of the button, which this build places a
    // little higher than the report's did.
    for (from, held, moves) in [
        ((1125.0, 200.8), 8, vec![(1074.0, 322.4), (1058.3, 361.1)]),
        ((1118.7, 202.6), 225, vec![(1093.4, 272.4)]),
    ] {
        let mut page = single_player();
        page.press(CONSTRUCTED);
        page.still();
        assert!(page.try_find(CONSTRUCTED).is_err());
        let at = center(&mut page, "button \"close\"");
        let shift = |(x, y): (f32, f32)| (x - from.0 + at.0, y - from.1 + at.1);
        let moves: Vec<_> = moves.into_iter().map(shift).collect();
        click(&mut page, at, held, &moves);
        page.find(CONSTRUCTED);
    }
}

/// A click while the menu still moves after a page change, a release in the same frame as its
/// press included, opens the page every time.
#[test]
fn a_click_during_the_page_change_opens_constructed() {
    let at = center(&mut single_player(), CONSTRUCTED);
    for after in (0..400).step_by(40) {
        for held in [0, 80] {
            let mut page = home();
            page.press(SINGLE_PLAYER);
            page.step(Duration::from_millis(after));
            click(&mut page, at, held, &[]);
            assert!(
                page.try_find(CONSTRUCTED).is_err(),
                "a click {after} ms into the page change, held {held} ms, did nothing"
            );
        }
    }
}

/// A mouse press that leaves its button and is released elsewhere still does nothing.
#[test]
fn a_press_released_off_its_button_does_nothing() {
    let mut page = single_player();
    let at = center(&mut page, CONSTRUCTED);
    mouse(&mut page, PointerPhase::Move, at);
    mouse(&mut page, PointerPhase::Down, at);
    mouse(&mut page, PointerPhase::Move, (40.0, 40.0));
    mouse(&mut page, PointerPhase::Up, (40.0, 40.0));
    page.still();
    page.find(CONSTRUCTED);
}
