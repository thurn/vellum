//! The text field, driven through the `Page` test driver: the bug report's description field,
//! edited in place with typing, keys, the clipboard and an input method, and typed into over the
//! table a bug report froze.

use app_client::Input;
use app_client::command::{Request, SessionCommand};
use app_client::driver::{Duration, KeyChord, Moment, OPEN, Page, Recording};
use game_probe::story::{Body, Story};
use glam::Vec2;
use kit_base::tokens::color;
use kit_frame::frame::Material;
use kit_probe::agent::Rule;
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{
    Button, Insets, Key, KeyCode, KeyPhase, Modifiers, Pointer, PointerKind, PointerPhase, Size,
    TextChange,
};
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::protocol::Side;
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

const FIELD: &str = "field \"description\"";

/// The sample table with the bug report describing the whole window, whose description field
/// is empty.
fn bug_report() -> Page {
    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    let recording = Recording(vec![FixtureMessage::game_update(&view.update())]);
    let size = Size {
        width: 1600.0,
        height: 900.0,
    };
    let mut page = Page::new(crate::test_data::data(), recording.into(), Side::YOU, size).unwrap();
    page.still();
    page.chord("Cmd+B");
    // The table freezes for its picture, then Space takes the whole window and the sheet
    // fades in.
    page.still();
    page.key(KeyCode::Space);
    page.still();
    page
}

/// Every request the client has made since the last call.
fn requests(page: &mut Page) -> Vec<Request> {
    std::iter::from_fn(|| page.next_request()).collect()
}

/// How many of the flat layer's panels are drawn in the color of type: the caret and the
/// underline of composing text. The text's glyphs, drawn in that color too, are not panels.
fn type_marks(page: &mut Page) -> usize {
    let frame = page.frame();
    (frame.draws[frame.layer as usize..].iter())
        .filter(|draw| draw.material == Material::Panel as u8 && draw.tint == color::TYPE)
        .count()
}

#[test]
fn the_text_cursor_shows_over_the_field_and_the_default_after_leaving_it() {
    use app_client::command::Cursor;
    let mut page = bug_report();
    requests(&mut page);
    let over = on_text(&mut page, 2.0);
    page.give_input(mouse(PointerPhase::Move, over));
    assert_eq!(requests(&mut page), vec![Request::SetCursor(Cursor::Text)]);
    // Moving within the field says nothing more.
    page.give_input(mouse(PointerPhase::Move, over + Vec2::new(3.0, 0.0)));
    assert_eq!(requests(&mut page), vec![]);
    page.give_input(mouse(PointerPhase::Move, Vec2::new(1.0, 1.0)));
    assert_eq!(
        requests(&mut page),
        vec![Request::SetCursor(Cursor::Default)]
    );
}

#[test]
fn backspace_after_moving_left_deletes_the_letter_before_the_caret() {
    let mut page = bug_report();
    page.type_text(FIELD, "abc");
    page.key(KeyCode::ArrowLeft);
    page.key(KeyCode::ArrowLeft);
    page.key(KeyCode::Backspace);
    let field = page.field("description");
    assert_eq!(field.text, "bc");
    assert_eq!(field.caret, 0, "the caret is at the text's start");
    assert_eq!(field.selection, None);
}

#[test]
fn cmd_x_copies_the_selection_and_leaves_the_rest() {
    let mut page = bug_report();
    page.type_text(FIELD, "abc");
    page.chord("Shift+ArrowLeft");
    page.chord("Shift+ArrowLeft");
    assert_eq!(page.field("description").selection, Some(1..3));
    requests(&mut page);
    page.chord("Cmd+X");
    assert_eq!(requests(&mut page), vec![Request::Copy("bc".to_owned())]);
    assert_eq!(page.field("description").text, "a");
}

#[test]
fn a_paste_inserts_the_clipboard_at_the_caret() {
    let mut page = bug_report();
    page.type_text(FIELD, "ab");
    page.key(KeyCode::ArrowLeft);
    requests(&mut page);
    page.chord("Cmd+V");
    assert_eq!(requests(&mut page), vec![Request::Paste]);
    page.give_input(Input::Device(DeviceInput::Paste("xy".to_owned())));
    let field = page.field("description");
    assert_eq!(field.text, "axyb");
    assert_eq!(field.caret, 3, "the caret is after the pasted text");
}

#[test]
fn composing_text_is_underlined_and_joins_the_text_when_committed() {
    let mut page = bug_report();
    page.type_text(FIELD, "a");
    assert_eq!(type_marks(&mut page), 1, "the caret");
    page.give_input(Input::Device(DeviceInput::Text(TextChange::Preedit(
        "ka".to_owned(),
    ))));
    assert_eq!(type_marks(&mut page), 2, "the caret and the underline");
    assert_eq!(
        page.field("description").text,
        "a",
        "not yet part of the text"
    );
    page.give_input(Input::Device(DeviceInput::Text(TextChange::Insert(
        "か".to_owned(),
    ))));
    assert_eq!(page.field("description").text, "aか");
    assert_eq!(type_marks(&mut page), 1, "the underline is gone");
}

#[test]
fn the_field_focused_as_the_form_opens_begins_text_entry_over_it() {
    let mut page = bug_report();
    let field = page.find(FIELD);
    let begun = requests(&mut page)
        .into_iter()
        .find_map(|request| match request {
            Request::BeginTextEntry { rect, text, .. } => Some((rect, text)),
            _ => None,
        });
    let (rect, text) = begun.expect("text entry begins");
    assert_eq!(text, "");
    assert!(
        (rect.x - field.rect().x).abs() < 0.01 && (rect.width - field.rect().width).abs() < 0.01,
        "over the field: {rect:?} and {:?}",
        field.rect()
    );
}

/// The primary button going `phase` at `point`.
fn mouse(phase: PointerPhase, point: Vec2) -> Input {
    Input::Device(DeviceInput::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase,
        position: point,
        button: Button::Primary,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    }))
}

/// A point on the first line of the field's text, `x` points in from its start: inside the
/// field's padding of 12 points at the side and 10 above.
fn on_text(page: &mut Page, x: f32) -> Vec2 {
    let field = page.find(FIELD).rect();
    Vec2::new(field.x + 12.0 + x, field.y + 10.0 + 8.0)
}

#[test]
fn a_double_click_selects_a_word_and_a_drag_selects_what_it_crosses() {
    let mut page = bug_report();
    page.type_text(FIELD, "one two");
    let start = on_text(&mut page, 2.0);
    for _ in 0..2 {
        page.give_input(mouse(PointerPhase::Down, start));
        page.give_input(mouse(PointerPhase::Up, start));
    }
    assert_eq!(page.field("description").selection, Some(0..3), "the word");
    page.step(Duration::from_millis(600));
    page.give_input(mouse(PointerPhase::Down, start));
    let end = on_text(&mut page, 400.0);
    page.give_input(mouse(PointerPhase::Move, end));
    page.give_input(mouse(PointerPhase::Up, end));
    let field = page.field("description");
    assert_eq!(
        field.selection,
        Some(0..7),
        "from the word's start to the end"
    );
}

#[test]
fn home_end_and_select_all() {
    let mut page = bug_report();
    page.type_text(FIELD, "one two");
    page.key(KeyCode::Home);
    assert_eq!(page.field("description").caret, 0);
    page.chord("Shift+End");
    assert_eq!(page.field("description").selection, Some(0..7));
    page.chord("Cmd+A");
    page.key(KeyCode::Delete);
    assert_eq!(page.field("description").text, "");
}

#[test]
fn a_field_is_named_and_its_text_fits() {
    let mut page = bug_report();
    page.type_text(
        FIELD,
        "The opponent's Opt never resolved after I passed priority.",
    );
    let faults: Vec<String> = (page.faults().iter())
        .filter(|fault| matches!(fault.rule, Rule::Named | Rule::TextFits))
        .map(|fault| fault.message.clone())
        .collect();
    assert_eq!(faults, Vec::<String>::new());
}

/// The table a player was typing a bug report over when they reported that typing lagged: a
/// shared-deck game at turn 10 with a spell resolving, in their 1728 by 1117 window, with the
/// report open over it, its whole window chosen and its description field focused.
/// The window the reported table was seen in.
const REPORTED_WINDOW: Size = Size {
    width: 1728.0,
    height: 1117.0,
};

fn reported_table() -> Page {
    let source = include_str!("../../../game_table/stories/bug-report-typing.story");
    let Body::Capture { capture, .. } = Story::parse(source).expect("the story parses").body else {
        panic!("bug-report-typing is a capture story");
    };
    let size = REPORTED_WINDOW;
    let recording = Recording(capture.messages).into();
    let mut page = Page::new(crate::test_data::data(), recording, Side::YOU, size)
        .expect("the views can be read")
        .with_catch_up(capture.catch_up);
    page.seek(&Moment::At(Duration(capture.at)))
        .expect("the reported moment");
    page.chord("Cmd+B");
    page.still();
    page.key(KeyCode::Space);
    page.still();
    requests(&mut page);
    page
}

/// How many glyphs the flat layer draws in the color of typed text inside the description
/// field. Buttons and other words share that color, so the field's box picks out the typed ones.
fn typed_glyphs(page: &mut Page) -> usize {
    let field = page.find(FIELD).rect();
    let frame = page.frame();
    (frame.draws[frame.layer as usize..].iter())
        .filter(|draw| draw.material == Material::Glyph as u8 && draw.tint == color::TYPE)
        .filter(|draw| {
            let clip = frame.view_projection.project_point3(glam::Vec3::new(
                draw.model[3],
                draw.model[7],
                draw.model[11],
            ));
            let x = f32::midpoint(clip.x, 1.0) * REPORTED_WINDOW.width;
            let y = (1.0 - clip.y) / 2.0 * REPORTED_WINDOW.height;
            x >= field.x && x <= field.right() && y >= field.y && y <= field.bottom()
        })
        .count()
}

/// The draws under the flat layer: the table the report froze.
fn table_draws(page: &mut Page) -> Vec<kit_frame::frame::Draw> {
    let frame = page.frame();
    frame.draws[..frame.layer as usize].to_vec()
}

/// A player said typing into the bug report lagged. Their frame log showed that the client
/// drew every frame on time, but took the key presses in bursts about 100 ms apart. This types
/// the start of what they typed, as the desktop host sends it (each key going down, its text,
/// and the key going up), and checks that the client's own part stays small. The frame after
/// each key shows its character. The table under the report does not move. And no key asks
/// the host for anything, such as a new picture of the table or a restart of the input method
/// over the field, which on macOS asks the input method for the field's place again.
#[test]
fn typing_over_a_reported_table_shows_each_character_next_frame_and_nothing_else() {
    let mut page = reported_table();
    let table = table_draws(&mut page);
    let before = typed_glyphs(&mut page);
    let typed = "there is a lot of lag";
    for (index, character) in typed.char_indices() {
        let name = if character == ' ' {
            "Space".to_owned()
        } else {
            character.to_ascii_uppercase().to_string()
        };
        let code = KeyChord::parse(&name).expect("a key's name").code;
        let key = |phase| {
            Input::Device(DeviceInput::Key(Key {
                code,
                phase,
                modifiers: Modifiers::default(),
            }))
        };
        page.give_input(key(KeyPhase::Down));
        page.give_input(Input::Device(DeviceInput::Text(TextChange::Insert(
            character.to_string(),
        ))));
        let so_far = &typed[..=index];
        assert_eq!(page.field("description").text, so_far);
        let glyphs = so_far.chars().count();
        assert_eq!(
            typed_glyphs(&mut page) - before,
            glyphs,
            "the frame after {character:?} draws {so_far:?}"
        );
        page.give_input(key(KeyPhase::Up));
        assert_eq!(requests(&mut page), Vec::new(), "typing {character:?}");
    }
    assert!(
        table_draws(&mut page) == table,
        "the table under the report stays as it froze"
    );
}

/// The iPad landscape window and safe-area insets recorded when tapping Submit required two taps.
const IPAD_WINDOW: Size = Size {
    width: 1180.0,
    height: 820.0,
};
const IPAD_RESTING_BOTTOM: f32 = 25.0;
const IPAD_KEYBOARD_BOTTOM: f32 = 422.0;

fn touch(phase: PointerPhase, point: Vec2) -> Input {
    Input::Device(DeviceInput::Pointer(Pointer {
        id: 1,
        kind: PointerKind::Touch,
        phase,
        position: point,
        button: Button::Primary,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    }))
}

fn set_bottom_inset(page: &mut Page, bottom: f32) {
    page.give_input(Input::Device(DeviceInput::Surface {
        size: IPAD_WINDOW,
        scale: 2.0,
        safe_area: Insets {
            bottom,
            ..Insets::default()
        },
    }));
    page.frame();
}

/// Opens the bug report over the Settings menu at the iPad landscape dimensions and keyboard
/// safe-area insets recorded when tapping Submit required two taps.
fn ipad_bug_report_with_keyboard() -> Page {
    let messages = vec![FixtureMessage::Event {
        event: OPEN.to_owned(),
        payload: "start".into(),
    }];
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        IPAD_WINDOW,
    )
    .unwrap()
    .with_scale(2.0)
    .with_safe_area(Insets {
        bottom: IPAD_RESTING_BOTTOM,
        ..Insets::default()
    });
    page.still();
    page.press("button \"Settings\"");
    page.still();
    page.chord("Cmd+B");
    page.still();
    page.key(KeyCode::Space);
    page.still();
    page.type_text(FIELD, "Why do I need to hit submit twice");
    set_bottom_inset(&mut page, IPAD_KEYBOARD_BOTTOM);
    requests(&mut page);
    page
}

/// Tapping a button while an iOS on-screen keyboard is open must not dismiss the keyboard on
/// Touch Down: iOS shrinks the bottom safe-area inset on `EndTextEntry`, shifting the dialog
/// down before Touch Up arrives at the original tap point.
#[test]
fn tapping_submit_with_the_ios_keyboard_open_submits_on_the_first_tap() {
    let mut page = ipad_bug_report_with_keyboard();
    let submit = page.find("button \"Submit\"").rect().centre();

    page.give_input(touch(PointerPhase::Down, submit));
    let down_requests = requests(&mut page);
    if down_requests
        .iter()
        .any(|request| matches!(request, Request::EndTextEntry))
    {
        // Simulate iOS's `UIResponder.keyboardWillHideNotification` arriving before Touch Up.
        set_bottom_inset(&mut page, IPAD_RESTING_BOTTOM);
    }
    page.give_input(touch(PointerPhase::Up, submit));
    let up_requests = requests(&mut page);

    assert!(
        up_requests
            .iter()
            .any(|request| matches!(request, Request::SaveBug { description, .. } if description == "Why do I need to hit submit twice")),
        "first tap on Submit must save the report; down={down_requests:?}, up={up_requests:?}"
    );
    assert!(
        up_requests
            .iter()
            .any(|request| matches!(request, Request::EndTextEntry)),
        "submitting must still end text entry on release; up={up_requests:?}"
    );
}

#[test]
fn pressing_submit_and_dragging_off_cancels_the_press() {
    let mut page = ipad_bug_report_with_keyboard();
    let submit = page.find("button \"Submit\"").rect().centre();
    let outside = Vec2::new(100.0, 100.0);

    page.give_input(touch(PointerPhase::Down, submit));
    let down_requests = requests(&mut page);
    page.give_input(touch(PointerPhase::Move, outside));
    page.give_input(touch(PointerPhase::Up, outside));
    let up_requests = requests(&mut page);

    assert!(
        !down_requests
            .iter()
            .chain(up_requests.iter())
            .any(|request| matches!(request, Request::SaveBug { .. })),
        "dragging off Submit before lifting must cancel the press"
    );
    assert!(
        !down_requests
            .iter()
            .chain(up_requests.iter())
            .any(|request| matches!(request, Request::EndTextEntry)),
        "cancelling a press by dragging off must keep the description field focused"
    );
}

#[test]
fn tapping_outside_the_text_field_dismisses_the_keyboard() {
    let mut page = ipad_bug_report_with_keyboard();
    let outside = Vec2::new(100.0, 100.0);

    page.give_input(touch(PointerPhase::Down, outside));
    page.give_input(touch(PointerPhase::Up, outside));
    let tapped = requests(&mut page);

    assert!(
        tapped
            .iter()
            .any(|request| matches!(request, Request::EndTextEntry)),
        "tapping a non-button area outside the text field must end text entry; requests={tapped:?}"
    );
    assert!(
        !tapped
            .iter()
            .any(|request| matches!(request, Request::SaveBug { .. })),
        "tapping outside must not submit the report"
    );
}

#[test]
fn tapping_join_with_the_ios_keyboard_open_joins_on_the_first_tap() {
    let messages = vec![
        FixtureMessage::Event {
            event: OPEN.to_owned(),
            payload: "start".into(),
        },
        FixtureMessage::response("join", &()),
    ];
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        IPAD_WINDOW,
    )
    .unwrap()
    .with_scale(2.0)
    .with_safe_area(Insets {
        bottom: IPAD_RESTING_BOTTOM,
        ..Insets::default()
    });
    page.still();
    page.press("button \"Multiplayer\"");
    page.still();
    page.type_text("field \"invite\"", "424242");
    set_bottom_inset(&mut page, IPAD_KEYBOARD_BOTTOM);
    requests(&mut page);
    page.take_commands();

    let join = page.find("button \"Join game\"").rect().centre();
    page.give_input(touch(PointerPhase::Down, join));
    let down_requests = requests(&mut page);
    if down_requests
        .iter()
        .any(|request| matches!(request, Request::EndTextEntry))
    {
        set_bottom_inset(&mut page, IPAD_RESTING_BOTTOM);
    }
    page.give_input(touch(PointerPhase::Up, join));
    let up_requests = requests(&mut page);
    let commands = page.take_commands();

    assert!(
        commands.iter().any(
            |command| matches!(command, SessionCommand::Join { invite, .. } if invite == "424242")
        ),
        "first tap on Join must send Join; down={down_requests:?}, up={up_requests:?}, commands={commands:?}"
    );
    assert!(
        up_requests
            .iter()
            .any(|request| matches!(request, Request::EndTextEntry)),
        "joining must still end text entry on release; up={up_requests:?}"
    );
}
