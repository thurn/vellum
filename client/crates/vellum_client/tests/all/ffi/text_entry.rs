//! How hosts that edit in place or supply a native control follow the focused field.

use super::*;
use kit_base::tokens::color;
use kit_frame::frame::{Frame, Material};
use vellum_client::ffi::{
    VELLUM_BUTTON_PRIMARY, VELLUM_COMMAND, VELLUM_CONTROL, VELLUM_PHASE_DOWN, VELLUM_PHASE_UP,
    VELLUM_REQUEST_END_TEXT_ENTRY, last_frame, vellum_client_pointer, vellum_client_text,
};

/// The gallery's story search field's text, as the app holds it.
///
/// # Safety
///
/// `app` must come from `vellum_client_new` and not be closed.
#[allow(unsafe_code)]
unsafe fn search(app: *mut VellumClient) -> String {
    // SAFETY: the caller's promise.
    unsafe { field(app, SEARCH) }
        .expect("the app has not failed")
        .text
}

/// The Multiplayer page's Join game field.
const INVITE: &str = app_screens::screens::start::INVITE;

/// The gallery's search field, which takes typing as soon as the gallery opens.
const SEARCH: &str = app_screens::screens::gallery::SEARCH;

#[test]
#[allow(unsafe_code)]
fn a_vellum_link_the_host_gives_opens_the_join_card_with_its_code() {
    let _hook = crate::write_failures::hook_lock();
    let dir = tempfile::tempdir().expect("a temporary home");
    let path = CString::new(dir.path().to_string_lossy().as_bytes()).expect("no NUL in the path");
    let (sender, woke) = channel::<u64>();
    let config = VellumConfig {
        fixture: std::ptr::null(),
        mode: VELLUM_MODE_COMPUTER,
        native_text_entry: 1,
        wake: Some(woken),
        context: std::ptr::from_ref(&sender).cast_mut().cast(),
        ..replay_config(&path)
    };
    vellum_client::ffi::disable_updater_for_test();
    // SAFETY: the config's strings live for the call, and the callback's sender outlives the
    // app, which is closed below.
    let app = unsafe { vellum_client_new(&raw const config) };
    assert!(!app.is_null(), "the app starts with no recording");
    // Only a hang reaches this limit: the session's first view comes within a second.
    woke.recv_timeout(Duration::from_secs(120))
        .expect("the start screen's first view wakes the host");
    let mut now = 1_000_000_000;
    // SAFETY: `app` came from `vellum_client_new` and is used on this thread only, and each
    // string lives for its call.
    unsafe {
        assert_eq!(vellum_client_offscreen(app, 1600, 900), VELLUM_STATUS_OK);
        let mut frame = || {
            now += 500_000_000;
            vellum_client_frame(app, now);
        };
        frame();
        assert!(!shows(app, INVITE), "the main menu has no Join game field");
        assert_eq!(
            vellum_client_invite(app, c"vellum://j/abc-123".as_ptr()),
            VELLUM_STATUS_OK
        );
        frame();
        assert!(
            shows(app, INVITE),
            "the Multiplayer page's Join card is open"
        );
        assert_eq!(
            field(app, INVITE).expect("the app has not failed").text,
            "abc-123",
            "the field holds the link's code"
        );

        // A second link replaces the text while the host is already editing this field.
        frame();
        let visible = last_frame(app).unwrap();
        let invite = visible
            .resolved
            .iter()
            .find(|e| visible.name(e.name) == INVITE)
            .unwrap();
        let at = (invite.corners[0] + invite.corners[2]) * 0.5;
        for phase in [VELLUM_PHASE_DOWN, VELLUM_PHASE_UP] {
            vellum_client_pointer(
                app,
                VellumPointer {
                    kind: VELLUM_POINTER_MOUSE,
                    button: VELLUM_BUTTON_PRIMARY,
                    phase,
                    x: at.x,
                    y: at.y,
                    ..VellumPointer::default()
                },
            );
        }
        frame();
        assert!(request_kinds(app).contains(&VELLUM_REQUEST_BEGIN_TEXT_ENTRY));
        assert_eq!(
            vellum_client_invite(app, c"vellum://j/next".as_ptr()),
            VELLUM_STATUS_OK
        );
        frame();
        let replaced = requests(app, |r| {
            assert_ne!(r.kind, VELLUM_REQUEST_END_TEXT_ENTRY);
            (r.kind == VELLUM_REQUEST_BEGIN_TEXT_ENTRY).then(|| {
                assert!(!r.text.is_null());
                assert_eq!(r.haptic & VELLUM_TEXT_ENTRY_MULTILINE, 0);
                CStr::from_ptr(r.text).to_owned()
            })
        });
        assert_eq!(
            replaced.into_iter().flatten().collect::<Vec<_>>(),
            [c"next".to_owned()]
        );
        vellum_client_close(app);
    }
}

/// A link that starts the app reaches the library before the session's first view does.
#[test]
#[allow(unsafe_code)]
fn a_link_that_starts_the_app_opens_the_multiplayer_page() {
    let _hook = crate::write_failures::hook_lock();
    let dir = tempfile::tempdir().expect("a temporary home");
    let path = CString::new(dir.path().to_string_lossy().as_bytes()).expect("no NUL in the path");
    let (sender, woke) = channel::<u64>();
    let config = VellumConfig {
        fixture: std::ptr::null(),
        mode: VELLUM_MODE_COMPUTER,
        native_text_entry: 1,
        wake: Some(woken),
        context: std::ptr::from_ref(&sender).cast_mut().cast(),
        ..replay_config(&path)
    };
    vellum_client::ffi::disable_updater_for_test();
    // SAFETY: the config's strings live for the call, and the callback's sender outlives the
    // app, which is closed below.
    let app = unsafe { vellum_client_new(&raw const config) };
    assert!(!app.is_null(), "the app starts with no recording");
    // SAFETY: `app` came from `vellum_client_new` and is used on this thread only, and each
    // string lives for its call.
    unsafe {
        assert_eq!(vellum_client_offscreen(app, 1600, 900), VELLUM_STATUS_OK);
        assert_eq!(
            vellum_client_invite(app, c"vellum://j/abc-123".as_ptr()),
            VELLUM_STATUS_OK
        );
        vellum_client_frame(app, 1_000_000_000);
        // Only a hang reaches this limit: the session's first view comes within a second.
        woke.recv_timeout(Duration::from_secs(120))
            .expect("the start screen's first view wakes the host");
        for frame in 3..6 {
            vellum_client_frame(app, frame * 500_000_000);
        }
        assert!(
            shows(app, INVITE),
            "the Multiplayer page's Join card is open"
        );
        assert_eq!(
            field(app, INVITE).expect("the app has not failed").text,
            "abc-123",
            "the field holds the link's code"
        );
        vellum_client_close(app);
    }
}

#[test]
#[allow(unsafe_code)]
fn a_computer_host_types_composes_and_pastes_into_the_gallerys_search_field() {
    // An older library handed off the gallery, whose search takes typing as soon as it opens.
    // Only a live host can verify that the restored field requests text input.
    let _hook = crate::write_failures::hook_lock();
    let legacy = br#"{"screen":"gallery"}"#;
    let dir = tempfile::tempdir().expect("a temporary home");
    let path = CString::new(dir.path().to_string_lossy().as_bytes()).expect("no NUL in the path");
    let (sender, woke) = channel::<u64>();
    let config = VellumConfig {
        fixture: std::ptr::null(),
        mode: VELLUM_MODE_COMPUTER,
        handoff: legacy.as_ptr(),
        handoff_len: u32::try_from(legacy.len()).unwrap(),
        wake: Some(woken),
        context: std::ptr::from_ref(&sender).cast_mut().cast(),
        ..replay_config(&path)
    };
    vellum_client::ffi::disable_updater_for_test();
    // SAFETY: the config's strings live for the call, and the callback's sender outlives the
    // app, which is closed below.
    let app = unsafe { vellum_client_new(&raw const config) };
    assert!(!app.is_null(), "the app starts with no recording");
    // Only a hang reaches this limit: the session's first view comes within a second.
    woke.recv_timeout(Duration::from_secs(120))
        .expect("the start screen's first view wakes the host");
    let mut now = 1_000_000_000;
    // SAFETY: `app` came from `vellum_client_new` and is used on this thread only, and each
    // string lives for its call.
    unsafe {
        assert_eq!(vellum_client_offscreen(app, 1600, 900), VELLUM_STATUS_OK);
        let mut frame = || {
            now += 16_666_667;
            vellum_client_frame(app, now);
        };
        frame();
        while !shows(app, SEARCH) {
            woke.recv_timeout(Duration::from_secs(120))
                .expect("the session wakes the host");
            frame();
        }
        assert!(request_kinds(app).contains(&VELLUM_REQUEST_BEGIN_TEXT_ENTRY));
        let restored: serde_json::Value = serde_json::from_slice(&handoff_of(app)).unwrap();
        assert_eq!(restored["screen"], "gallery");

        assert_eq!(
            vellum_client_text_insert(app, c"12".as_ptr()),
            VELLUM_STATUS_OK
        );
        frame();
        assert_eq!(search(app), "12", "typed text is inserted at the caret");
        let visible = last_frame(app).unwrap();
        assert!(lines(&visible, SEARCH) > 0);
        assert!(has_caret(&visible));
        assert_eq!(vellum_client_offscreen(app, 1200, 800), VELLUM_STATUS_OK);
        frame();
        assert!(!request_kinds(app).contains(&VELLUM_REQUEST_UPDATE_TEXT_ENTRY));

        assert_eq!(
            vellum_client_text_preedit(app, c"3".as_ptr()),
            VELLUM_STATUS_OK
        );
        frame();
        assert_eq!(
            search(app),
            "12",
            "composing text is not yet part of the field's text"
        );
        press(app, key_value(KeyCode::Backspace));
        frame();
        assert_eq!(
            search(app),
            "12",
            "while an input method composes, its keys are its own"
        );
        assert_eq!(
            vellum_client_text_preedit(app, c"".as_ptr()),
            VELLUM_STATUS_OK
        );
        press(app, key_value(KeyCode::Backspace));
        frame();
        assert_eq!(
            search(app),
            "1",
            "an empty preedit ends composing, so Backspace deletes again"
        );

        assert_eq!(vellum_client_paste(app, c"45".as_ptr()), VELLUM_STATUS_OK);
        frame();
        assert_eq!(search(app), "145", "pasted text is inserted at the caret");

        let wheel = VellumPointer {
            kind: VELLUM_POINTER_MOUSE,
            phase: VELLUM_PHASE_WHEEL,
            x: 800.0,
            y: 450.0,
            button: VELLUM_BUTTON_NONE,
            wheel_y: 1.0,
            ..VellumPointer::default()
        };
        assert_eq!(
            vellum_client_pointer_wheel(app, wheel, VELLUM_WHEEL_LINES),
            VELLUM_STATUS_OK
        );
        frame();
        assert_eq!(
            search(app),
            "145",
            "a wheel turn leaves the field's text alone"
        );
        assert_eq!(vellum_client_status(app), VELLUM_STATUS_OK);
        vellum_client_close(app);
    }
}

/// The field's lines include its placeholder, even when the frame omits the actual words.
fn lines(frame: &Frame, name: &str) -> usize {
    let index = frame
        .resolved
        .iter()
        .position(|e| frame.name(e.name) == name)
        .expect("the field is on screen");
    frame
        .lines
        .iter()
        .filter(|line| line.element as usize == index)
        .count()
}

fn has_caret(frame: &Frame) -> bool {
    frame.draws[frame.layer as usize..]
        .iter()
        .any(|draw| draw.material == Material::Panel as u8 && draw.tint == color::TYPE)
}

/// Presses a platform command shortcut and draws after each key event.
///
/// # Safety
///
/// The client must be live on this thread.
#[allow(unsafe_code)]
unsafe fn shortcut(app: *mut VellumClient, key: KeyCode, draw: &mut impl FnMut()) {
    // SAFETY: the caller keeps the client open.
    unsafe {
        let modifiers = if cfg!(target_os = "macos") {
            VELLUM_COMMAND
        } else {
            VELLUM_CONTROL
        };
        for phase in [VELLUM_KEY_DOWN, VELLUM_KEY_UP] {
            vellum_client_key(
                app,
                VellumKey {
                    code: key_value(key),
                    phase,
                    modifiers,
                },
            );
            draw();
        }
    }
}

/// Checks the geometry and font size against the placeholder the library draws.
fn check_placeholder(frame: &Frame, name: &str, flags: u32, x: f32, width: f32) {
    let placeholder = frame
        .lines
        .iter()
        .find(|line| frame.name(frame.resolved[line.element as usize].name) == name)
        .expect("the empty field shows its placeholder");
    assert!((f32::from(u16::try_from(flags >> 8).unwrap()) - placeholder.size * 10.0).abs() <= 0.5);
    let field_box = frame.resolved[placeholder.element as usize].corners;
    assert!(x > field_box[0].x && width < field_box[1].x - field_box[0].x);
    assert!(!has_caret(frame));
}

#[test]
#[allow(unsafe_code)]
fn a_native_description_moves_without_resetting_and_the_console_edits_locally() {
    let _hook = crate::write_failures::hook_lock();
    let dir = tempfile::tempdir().unwrap();
    let path = CString::new(dir.path().to_string_lossy().as_bytes()).unwrap();
    let (sender, woke) = channel::<u64>();
    let config = VellumConfig {
        fixture: std::ptr::null(),
        mode: VELLUM_MODE_COMPUTER,
        native_text_entry: 1,
        wake: Some(woken),
        context: std::ptr::from_ref(&sender).cast_mut().cast(),
        ..replay_config(&path)
    };
    vellum_client::ffi::disable_updater_for_test();
    // SAFETY: the config lives for the call. The sender outlives the client, which runs
    // on this thread until close. Each input string lives through its call.
    unsafe {
        let app = vellum_client_new(&raw const config);
        assert!(!app.is_null());
        woke.recv_timeout(Duration::from_secs(120))
            .expect("the start screen wakes the host");
        assert_eq!(vellum_client_offscreen(app, 1600, 900), VELLUM_STATUS_OK);
        let mut now = 0;
        let mut draw = || {
            now += 500_000_000;
            vellum_client_frame(app, now);
        };
        draw();
        shortcut(app, KeyCode::B, &mut draw);
        // Wait out the frozen frames, then select the whole window for the report.
        draw();
        draw();
        press(app, key_value(KeyCode::Enter));
        draw();
        draw();
        let entries = || requests(app, |r| (r.kind, r.haptic, r.x, r.width, r.text.is_null()));
        let opening = entries();
        let &(_, flags, x, width, no_text) = opening
            .iter()
            .find(|r| r.0 == VELLUM_REQUEST_BEGIN_TEXT_ENTRY)
            .expect("the description takes focus");
        assert!(!no_text);
        assert_eq!(flags & 1, VELLUM_TEXT_ENTRY_MULTILINE);
        let frame = last_frame(app).unwrap();
        let name = app_screens::screens::bug_report::DESCRIPTION;
        check_placeholder(&frame, name, flags, x, width);

        assert_eq!(
            vellum_client_text(app, c"one\ntwo".as_ptr()),
            VELLUM_STATUS_OK
        );
        draw();
        assert_eq!(field(app, name).unwrap().text, "one\ntwo");
        let frame = last_frame(app).unwrap();
        assert_eq!(lines(&frame, name), 0);
        assert!(!has_caret(&frame));
        shortcut(app, KeyCode::A, &mut draw);
        assert!(field(app, name).unwrap().selection.is_some());
        let selected = last_frame(app).unwrap();
        assert!(!selected.draws[selected.layer as usize..].iter().any(|draw|
            draw.material == Material::Panel as u8 && draw.tint == color::CYAN_SOFT
        ));
        assert!(!request_kinds(app).contains(&VELLUM_REQUEST_BEGIN_TEXT_ENTRY));

        assert_eq!(vellum_client_offscreen(app, 1200, 800), VELLUM_STATUS_OK);
        draw();
        let resized = entries();
        assert!(
            !resized
                .iter()
                .any(|r| r.0 == VELLUM_REQUEST_BEGIN_TEXT_ENTRY)
        );
        assert!(
            resized.iter().any(|&(kind, bits, left, w, null)| {
                kind == VELLUM_REQUEST_UPDATE_TEXT_ENTRY
                    && bits == flags
                    && null
                    && ((left - x).abs() > 0.1 || (w - width).abs() > 0.1)
            }),
            "{resized:?}"
        );
        assert_eq!(field(app, name).unwrap().text, "one\ntwo");

        assert_eq!(vellum_client_open_console(app), VELLUM_STATUS_OK);
        draw();
        let opened = request_kinds(app);
        assert!(opened.contains(&VELLUM_REQUEST_END_TEXT_ENTRY));
        assert!(!opened.contains(&VELLUM_REQUEST_BEGIN_TEXT_ENTRY));
        assert_eq!(
            vellum_client_text_insert(app, c"status".as_ptr()),
            VELLUM_STATUS_OK
        );
        draw();
        let console = last_frame(app).unwrap();
        assert!(lines(&console, "console-input") > 0);
        assert!(has_caret(&console));
        assert!(!request_kinds(app).iter().any(|kind| matches!(
            *kind,
            VELLUM_REQUEST_BEGIN_TEXT_ENTRY
                | VELLUM_REQUEST_UPDATE_TEXT_ENTRY
                | VELLUM_REQUEST_END_TEXT_ENTRY
        )));
        vellum_client_close(app);
    }
}
