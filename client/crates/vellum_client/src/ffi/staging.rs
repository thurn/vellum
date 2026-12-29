//! Exclusive desktop ownership passes from the preparation worker to the display
//! thread and then to the retirement worker. Only the display thread owns a window.
#![allow(unsafe_code)]

use std::ffi::c_char;

use app_client::Screen;
use kit_ui::input::Tier;

use super::{
    VELLUM_STATUS_FAILED, VELLUM_STATUS_OK, VellumClient, VellumConfig, new, vellum_client_close,
    with_client,
};

/// Whether this frame can hand Start to a replacement, and which graphics tier to use.
///
/// # Safety
/// The caller exclusively owns a live client.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_swap_ready(app: *mut VellumClient) -> u32 {
    // SAFETY: The host owns the client for this call.
    unsafe {
        with_client(app, 0, |app| {
            let client = app.surface_host.client();
            if !app.computer
                || app.pending_recovery_reload
                || client.screen() != Screen::Start
                || !client.ready_for_swap()
            {
                return 0;
            }
            match client.tier() {
                Tier::Baseline => 1,
                Tier::Enhanced => 2,
            }
        })
    }
}

/// Starts a replacement without access to the native window.
///
/// # Safety
/// As for `vellum_client_new_with_language`. The host transfers the returned
/// pointer to the display thread before attaching a native window.
pub unsafe fn prepare(
    modes: crate::session::ModeFactory,
    config: *const VellumConfig,
    language: *const c_char,
    width: u32,
    height: u32,
    scale: f32,
    tier: u32,
) -> *mut VellumClient {
    let tier = match tier {
        1 => Tier::Baseline,
        2 => Tier::Enhanced,
        _ => return std::ptr::null_mut(),
    };
    // SAFETY: The host supplied the same config and strings as for a normal launch.
    let app = unsafe { new::start_from_config(modes, config, language, true, true, None) };
    // SAFETY: The worker still owns this new client.
    let ready = unsafe {
        with_client(app, false, |app| {
            match app.surface_host.stage(width, height, scale, tier) {
                Ok(()) => true,
                Err(error) => {
                    super::services::start_error(Some(&error));
                    false
                }
            }
        })
    };
    if ready {
        app
    } else {
        // SAFETY: Nothing else has seen the client and no native surface is attached.
        unsafe { vellum_client_close(app) };
        std::ptr::null_mut()
    }
}

/// Accepts the old client's final state once, before the first presentation.
///
/// # Safety
/// The host owns the client and supplies the old library's handoff for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_activate(
    app: *mut VellumClient,
    bytes: *const u8,
    length: u32,
) -> u32 {
    // SAFETY: The host keeps the old handoff alive throughout the call.
    unsafe {
        with_client(app, VELLUM_STATUS_FAILED, |app| {
            if !app.staged {
                return VELLUM_STATUS_FAILED;
            }
            let Some(handoff) = new::read_handoff(bytes, length) else {
                return VELLUM_STATUS_FAILED;
            };
            app.surface_host.activate(&handoff);
            app.staged = false;
            VELLUM_STATUS_OK
        })
    }
}

/// Claims the desktop console endpoint after retirement.
///
/// # Safety
/// The caller exclusively owns the active client.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vellum_client_retired(app: *mut VellumClient) {
    // SAFETY: The host owns the client for the call.
    unsafe { with_client(app, (), |app| app.surface_host.retired()) };
}
