//! C exports for text entry and opening the debug console.

use std::ffi::c_char;

use kit_ui::input::TextChange;

use super::{VELLUM_STATUS_FAILED, VELLUM_STATUS_OK, VellumClient, optional, with_client};

/// Asks the client to open the debug console overlay.
///
/// # Safety
///
/// `app` must come from `vellum_client_new`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_open_console(app: *mut VellumClient) -> u32 {
    // SAFETY: `app` is the host's pointer from `vellum_client_new`, used on one thread.
    unsafe {
        with_client(app, VELLUM_STATUS_FAILED, |app| {
            app.surface_host.open_console();
            VELLUM_STATUS_OK
        })
    }
}

/// Hands the client the text change `change` makes of the host's UTF-8 string, or does nothing
/// for NULL.
///
/// # Safety
///
/// `app` must come from `vellum_client_new`, and `utf8` be NULL or valid and NUL-terminated for the
/// length of the call.
#[allow(unsafe_code)]
unsafe fn text_change(
    app: *mut VellumClient,
    utf8: *const c_char,
    change: fn(String) -> TextChange,
) -> u32 {
    // SAFETY: the caller's promises.
    unsafe {
        with_client(app, VELLUM_STATUS_FAILED, |app| {
            if let Some(text) = optional(utf8) {
                app.surface_host.text_change(change(text));
            }
            VELLUM_STATUS_OK
        })
    }
}

/// The edited field's whole new contents, UTF-8. NULL is ignored.
///
/// # Safety
///
/// `app` must come from `vellum_client_new`, and `utf8` be NULL or valid and NUL-terminated for the
/// length of the call.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_text(app: *mut VellumClient, utf8: *const c_char) -> u32 {
    // SAFETY: the caller's promises, passed on.
    unsafe { text_change(app, utf8, TextChange::Replace) }
}

/// Characters typed, or committed by an input method, inserted at the caret of the field the
/// library edits in place, UTF-8. NULL is ignored.
///
/// # Safety
///
/// As for `vellum_client_text`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_text_insert(
    app: *mut VellumClient,
    utf8: *const c_char,
) -> u32 {
    // SAFETY: the caller's promises, passed on.
    unsafe { text_change(app, utf8, TextChange::Insert) }
}

/// The text an input method is composing, UTF-8, shown at the caret and not yet part of the
/// field's text. An empty string ends the composing. NULL is ignored.
///
/// # Safety
///
/// As for `vellum_client_text`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_text_preedit(
    app: *mut VellumClient,
    utf8: *const c_char,
) -> u32 {
    // SAFETY: the caller's promises, passed on.
    unsafe { text_change(app, utf8, TextChange::Preedit) }
}

/// The clipboard's text, UTF-8, the host's answer to `VELLUM_REQUEST_PASTE`. NULL is ignored.
///
/// # Safety
///
/// As for `vellum_client_text`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_paste(app: *mut VellumClient, utf8: *const c_char) -> u32 {
    // SAFETY: the caller's promises.
    unsafe {
        with_client(app, VELLUM_STATUS_FAILED, |app| {
            if let Some(text) = optional(utf8) {
                app.surface_host.paste(text);
            }
            VELLUM_STATUS_OK
        })
    }
}

/// A `vellum://j/<code>` link the operating system opened the app with, UTF-8. The client shows
/// the Multiplayer page with the code in its Join game field. NULL is ignored.
///
/// # Safety
///
/// As for `vellum_client_text`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_invite(app: *mut VellumClient, utf8: *const c_char) -> u32 {
    // SAFETY: the caller's promises.
    unsafe {
        with_client(app, VELLUM_STATUS_FAILED, |app| {
            if let Some(link) = optional(utf8) {
                app.surface_host.invite(link);
            }
            VELLUM_STATUS_OK
        })
    }
}

/// An external installer URL for a newer release (such as an `AltStore` Classic or `SideStore`
/// install link), UTF-8, or NULL to clear it. May be called before or after the first surface.
///
/// # Safety
///
/// As for `vellum_client_text`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_update_available(
    app: *mut VellumClient,
    url: *const c_char,
) -> u32 {
    // SAFETY: the caller's promises.
    unsafe {
        with_client(app, VELLUM_STATUS_FAILED, |app| {
            let url = optional(url).filter(|url| !url.is_empty());
            app.surface_host.update_available(url);
            VELLUM_STATUS_OK
        })
    }
}

/// Height in logical points of the on-screen keyboard covering the bottom of the view, or 0 while
/// it is down. May be called before or after the first surface.
///
/// # Safety
///
/// `app` must come from `vellum_client_new`.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_keyboard(app: *mut VellumClient, height: f32) -> u32 {
    // SAFETY: the caller's promises.
    unsafe {
        with_client(app, VELLUM_STATUS_FAILED, |app| {
            app.surface_host.keyboard(height);
            VELLUM_STATUS_OK
        })
    }
}
