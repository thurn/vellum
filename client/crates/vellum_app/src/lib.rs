//! The native libraries and executable share the same installed modes.

use std::sync::LazyLock;

use vellum_client::app::AppModes;
pub use vellum_client::ffi;
use vellum_client::session::{ModeFactory, Selection};
use vellum_module::Modes;
use vellum_module_registry_client::REGISTRATIONS;
use vellum_module_registry_rules::{MODES, MODULE_VERSIONS};

mod menu;

fn select(id: &str) -> Selection {
    static RULES: LazyLock<Modes> =
        LazyLock::new(|| Modes::new(MODES).expect("valid generated modes"));
    Selection::find(id, &RULES, REGISTRATIONS)
}

const INSTALLED: AppModes = AppModes {
    menu: menu::installed,
    games: ModeFactory::new(select, MODULE_VERSIONS),
    clients: REGISTRATIONS,
};

vellum_client::client_constructors!(super::INSTALLED, unsafe(no_mangle));

/// Start the standalone executable with the same modes as the native hosts.
#[cfg(all(
    feature = "winit-host",
    not(any(target_os = "ios", target_os = "android"))
))]
pub fn run() -> std::process::ExitCode {
    vellum_client::command::run_with_modes(INSTALLED)
}
