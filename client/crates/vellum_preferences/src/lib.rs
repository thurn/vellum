//! The operating system's preferences that the client follows: the player's language and whether
//! they asked for reduced motion.
//!
//! Both desktop hosts, the developer host (`vellum_host`) and the installed host
//! (`vellum_desktop`), read them here and send them to the client as input, so the client core
//! never reads system state directly. Each host keeps its own observer of later changes, because
//! the two can run in one process and an Objective-C class name may be registered only once.

mod language;
mod player_name;

#[cfg(target_os = "linux")]
mod gnome_motion;
#[cfg(windows)]
mod windows_motion;

#[cfg(target_os = "linux")]
pub use gnome_motion::read as gnome_reduce_motion;
pub use language::system_language;
pub use player_name::system_player_name;

/// Whether the player asked the system for reduced motion: `Some(true)` when they did,
/// `Some(false)` when they did not, and `None` when the system could not say.
///
/// macOS reads Accessibility's Reduce Motion and Windows reads the client-area animation setting.
/// Other systems give `None`. On Linux, [`gnome_reduce_motion`] reads GNOME's setting, but it
/// starts a process, so the host decides when to pay for it.
#[must_use]
pub fn reduce_motion() -> Option<bool> {
    #[cfg(target_os = "macos")]
    {
        Some(objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion())
    }
    #[cfg(windows)]
    {
        windows_motion::reduce_motion()
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        None
    }
}
