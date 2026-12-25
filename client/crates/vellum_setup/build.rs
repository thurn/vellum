//! Gives `VellumSetup.exe` its icon, manifest and version information.

include!("resources.rs");

fn main() {
    embed_windows_resources("setup.rc");
}
