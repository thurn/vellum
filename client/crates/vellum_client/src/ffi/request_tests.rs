//! Tests of how each app `Request` crosses the C interface as a `VellumRequest`.

use std::ffi::{CStr, CString};
use std::path::PathBuf;

use app_client::command::{Haptic, Request};
use app_client::settings::Settings;
use kit_frame::frame::ElementId;
use kit_ui::input::Rect;

use super::request_kinds::*;
use super::types::{VellumRequest, request_to_c};

/// `request` as the header's struct, and its text as Rust's.
fn convert(request: &Request) -> Option<(VellumRequest, Option<String>)> {
    let mut text = CString::default();
    let out = request_to_c(request, &mut text)?;
    let read = (!out.text.is_null()).then(|| {
        // SAFETY: a non-null `text` points into `text`, which is alive here.
        #[allow(unsafe_code)]
        let read = unsafe { CStr::from_ptr(out.text) };
        read.to_string_lossy().into_owned()
    });
    Some((out, read))
}

#[test]
fn each_request_crosses_with_its_kind_rectangle_and_text() {
    let (begin, text) = convert(&Request::BeginTextEntry {
        field: ElementId(7),
        rect: Rect {
            x: 1.0,
            y: 2.0,
            width: 30.0,
            height: 4.0,
        },
        text: "héllo".to_owned(),
        multiline: true,
        font_size: 16.26,
    })
    .expect("crosses");
    assert_eq!(
        (begin.kind, begin.x, begin.y, begin.width, begin.height),
        (VELLUM_REQUEST_BEGIN_TEXT_ENTRY, 1.0, 2.0, 30.0, 4.0)
    );
    assert_eq!(text.as_deref(), Some("héllo"));

    assert_eq!(begin.haptic, (163 << 8) | VELLUM_TEXT_ENTRY_MULTILINE);
    let (update, text) = convert(&Request::UpdateTextEntry {
        field: ElementId(7),
        rect: Rect {
            x: 3.0,
            y: 7.0,
            width: 40.0,
            height: 25.0,
        },
        multiline: false,
        font_size: 12.0,
    })
    .expect("crosses");
    assert_eq!(
        (update.kind, update.x, update.y, update.width, update.height),
        (VELLUM_REQUEST_UPDATE_TEXT_ENTRY, 3.0, 7.0, 40.0, 25.0)
    );
    assert_eq!((update.haptic, text), (120 << 8, None));

    let (end, text) = convert(&Request::EndTextEntry).expect("crosses");
    assert_eq!((end.kind, text), (VELLUM_REQUEST_END_TEXT_ENTRY, None));

    let (share, text) = convert(&Request::Share {
        path: PathBuf::from("/tmp/game.json"),
    })
    .expect("crosses");
    assert_eq!(share.kind, VELLUM_REQUEST_SHARE);
    assert_eq!(text.as_deref(), Some("/tmp/game.json"));

    for (haptic, value) in [
        (Haptic::Light, VELLUM_HAPTIC_LIGHT),
        (Haptic::Medium, VELLUM_HAPTIC_MEDIUM),
    ] {
        let (out, text) = convert(&Request::Haptic(haptic)).expect("crosses");
        assert_eq!(
            (out.kind, out.haptic, text),
            (VELLUM_REQUEST_HAPTIC, value, None)
        );
    }

    let (url, text) =
        convert(&Request::OpenUrl("https://example.com/a\0b".to_owned())).expect("crosses");
    assert_eq!(url.kind, VELLUM_REQUEST_OPEN_URL);
    assert_eq!(text.as_deref(), Some("https://example.com/ab"));

    let recovery = Request::Reload(Some("asked"));
    for (request, kind, expected) in [
        (Request::Quit, VELLUM_REQUEST_QUIT, None),
        (Request::Uninstall, VELLUM_REQUEST_UNINSTALL, None),
        (Request::Copy("a".into()), VELLUM_REQUEST_COPY, Some("a")),
        (
            Request::ShareText("vellum://j/abc".into()),
            VELLUM_REQUEST_SHARE_TEXT,
            Some("vellum://j/abc"),
        ),
        (Request::Paste, VELLUM_REQUEST_PASTE, None),
        (
            Request::SwapLibrary("abc123".to_owned()),
            VELLUM_REQUEST_SWAP,
            Some("abc123"),
        ),
        (Request::Reload(None), VELLUM_REQUEST_RELOAD, None),
        (recovery, VELLUM_REQUEST_RELOAD, Some("asked")),
    ] {
        let (out, text) = convert(&request).expect("crosses");
        assert_eq!((out.kind, text.as_deref()), (kind, expected), "{request:?}");
    }
}

#[test]
fn requests_the_app_keeps_do_not_cross() {
    for request in [
        Request::SaveSettings(Settings::default()),
        Request::Music(None),
        Request::Audio {
            master: 100,
            music: 50,
            effects: 50,
            muted: false,
        },
    ] {
        assert!(convert(&request).is_none(), "{request:?} crossed");
    }
}
