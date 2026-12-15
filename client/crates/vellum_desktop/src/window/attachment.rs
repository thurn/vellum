//! Only the event thread reads the window handles and changes its presentation surface.

use super::{Client, Layer, Translator, Window};

/// Gives `client` the window at its current size and scale.
#[cfg_attr(
    not(target_os = "macos"),
    expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "on macOS Layer owns a Retained<CAMetalLayer>"
    )
)]
pub(super) fn attach(
    client: &mut Client,
    window: &Window,
    translator: &Translator,
    layer: &Layer,
) -> Result<(), String> {
    let _ = (window, layer);
    let size = translator.size();
    let scale = translator.scale();
    // Only AppKit reports a safe area for a desktop window; Windows and Linux draw nothing over
    // a window's content.
    #[cfg(not(target_os = "macos"))]
    let safe_area = crate::ffi::VellumInsets::default();
    #[cfg(target_os = "macos")]
    let safe_area = layer.safe_area();
    #[cfg(target_os = "macos")]
    let (kind, handles) = {
        layer.fit(scale);
        (
            crate::ffi::VELLUM_WINDOW_APPKIT_VIEW,
            (layer.layer(), std::ptr::null_mut()),
        )
    };
    #[cfg(windows)]
    let (kind, handles) = (
        crate::ffi::VELLUM_WINDOW_WIN32,
        crate::windows::handles(window).ok_or("the window has no Win32 handle")?,
    );
    #[cfg(target_os = "linux")]
    let (kind, handles) =
        crate::linux::handles(window).ok_or("the window has no X11 or Wayland handle")?;
    #[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
    let (kind, handles): (u32, _) = (u32::MAX, (std::ptr::null_mut(), std::ptr::null_mut()));
    // SAFETY: the layer or window lives in `Running` beside the client, which closes first.
    #[expect(unsafe_code, reason = "handing the library the window")]
    unsafe {
        client.surface_window(
            kind,
            handles,
            (size.width.max(1), size.height.max(1)),
            scale as f32,
            safe_area,
        )
    }
}
