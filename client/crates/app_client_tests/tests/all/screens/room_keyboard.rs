//! Room layout behavior when an on-screen or hardware keyboard appears on iPad, compared with a
//! genuinely smaller window.

use super::room::{INVITE, in_room, ipad_window, room, seat};
use app_client::Input;
use kit_base::geometry::Window;
use kit_ui::input::{Input as DeviceInput, Insets, Size, TextChange};
use vellum_protocol::multiplayer::{RoomState, RoomView, SeatPlayer};

#[test]
fn ipad_room_keyboard_keeps_card_scale_and_restores_geometry_for_guest_and_host() {
    let guest_view = RoomView {
        mode: None,
        options: vellum_protocol::MatchOptions::default(),
        format: "constructed".to_owned(),
        invite: INVITE.to_owned(),
        seats: vec![
            seat(
                SeatPlayer::Host {
                    name: "dthurn".into(),
                },
                Some("legacy-lands"),
                false,
            ),
            seat(
                SeatPlayer::Guest {
                    name: String::new(),
                },
                Some("legacy-jeskai-control"),
                false,
            ),
        ],
        you: 1,
        supplement: None,
        state: RoomState::Gathering,
    };
    assert_ipad_room_keyboard("guest", guest_view);
    assert_ipad_room_keyboard("host", room(0, false));
}

fn assert_ipad_room_keyboard(label: &str, view: RoomView) {
    let ipad = ipad_window();
    let mut page = in_room(view);
    page.resize(ipad);
    page.still();

    let card_before = page.find("region \"menu\"").rect();
    let title_before = page.find("text \"Room\"").rect();
    let field_before = page.find("field \"your name\"").rect();
    let deck_before = page.find("button \"YOUR DECK\"").rect();
    let close_before = page.find("button \"close\"").rect();

    page.press("field \"your name\"");
    page.still();
    page.give_input(Input::Device(DeviceInput::Text(TextChange::Replace(
        "Alex".into(),
    ))));
    page.still();
    assert_eq!(page.field("your name").text, "Alex");
    assert_eq!(page.field("your name").caret, 4);

    // Hardware keyboard shortcut bar: card keeps its resting size and stays above the bar.
    page.give_input(Input::Device(DeviceInput::Keyboard(65.0)));
    page.still();
    let card_hw = page.find("region \"menu\"").rect();
    assert!(
        (card_hw.width - card_before.width).abs() <= 1.0
            && (card_hw.height - card_before.height).abs() <= 1.0
            && card_hw.bottom() <= ipad.size.height - 65.0,
        "{label} hardware keyboard changed card: {card_before:?} -> {card_hw:?}"
    );
    assert_eq!(page.field("your name").text, "Alex");
    assert_eq!(page.field("your name").caret, 4);

    // Intermediate and full soft keyboard frames keep resting width, title size and control sizes.
    for keyboard in [200.0_f32, 380.0_f32] {
        page.give_input(Input::Device(DeviceInput::Keyboard(keyboard)));
        page.still();
        let card = page.find("region \"menu\"").rect();
        let title = page.find("text \"Room\"").rect();
        let field = page.find("field \"your name\"").rect();
        let deck = page.find("button \"YOUR DECK\"").rect();
        let close = page.find("button \"close\"").rect();
        let ceiling = ipad.size.height - keyboard;

        assert!(
            (card.width - card_before.width).abs() <= 1.0 && card.bottom() <= ceiling + 1.0,
            "{label} keyboard {keyboard} card: {card_before:?} -> {card:?} (ceiling {ceiling})"
        );
        assert!(
            (title.height - title_before.height).abs() <= 1.0
                && (field.width - field_before.width).abs() <= 1.0
                && (field.height - field_before.height).abs() <= 1.0
                && field.y >= 0.0
                && field.bottom() <= ceiling + 1.0,
            "{label} keyboard {keyboard} field/title: {field_before:?} -> {field:?}, {title_before:?} -> {title:?}"
        );
        assert!(
            (deck.width - deck_before.width).abs() <= 1.0
                && (deck.height - deck_before.height).abs() <= 1.0
                && (close.width - close_before.width).abs() <= 1.0
                && (close.height - close_before.height).abs() <= 1.0,
            "{label} keyboard {keyboard} hit targets changed: deck {deck:?}, close {close:?}"
        );
        assert_eq!(page.field("your name").text, "Alex");
        assert_eq!(page.field("your name").caret, 4);
    }

    // Typing with the keyboard raised and dismissing restores resting geometry and preserves caret.
    page.give_input(Input::Device(DeviceInput::Text(TextChange::Insert(
        "!".into(),
    ))));
    page.still();
    page.give_input(Input::Device(DeviceInput::Keyboard(0.0)));
    page.still();
    let card_after = page.find("region \"menu\"").rect();
    let field_after = page.find("field \"your name\"").rect();
    assert!(
        (card_after.x - card_before.x).abs() <= 1.0
            && (card_after.y - card_before.y).abs() <= 1.0
            && (card_after.width - card_before.width).abs() <= 1.0
            && (card_after.height - card_before.height).abs() <= 1.0
            && (field_after.x - field_before.x).abs() <= 1.0
            && (field_after.y - field_before.y).abs() <= 1.0,
        "{label} dismissal did not restore geometry: card {card_before:?} -> {card_after:?}, field {field_before:?} -> {field_after:?}"
    );
    assert_eq!(page.field("your name").text, "Alex!");
    assert_eq!(page.field("your name").caret, 5);
}

#[test]
fn genuinely_smaller_window_still_scales_room_card_down() {
    let mut page = in_room(room(1, false));
    page.resize(ipad_window());
    page.still();
    let ipad_card = page.find("region \"menu\"").rect();

    page.resize(Window {
        size: Size {
            width: 780.0,
            height: 360.0,
        },
        scale: 2.0,
        safe_area: Insets {
            bottom: 21.0,
            left: 44.0,
            ..Insets::default()
        },
        keyboard: 0.0,
        size_class: None,
    });
    page.still();
    let small_card = page.find("region \"menu\"").rect();
    assert!(
        small_card.width < ipad_card.width - 100.0 && small_card.height < ipad_card.height - 200.0,
        "smaller window should scale card down: {ipad_card:?} -> {small_card:?}"
    );
}
