//! The final library for the desktop, iOS and Android hosts. Linking the client
//! exports its unmangled C and JNI entry points, including the host constructors.
//! The standalone executable links this same assembly through `run`.

#[cfg(all(
    feature = "winit-host",
    not(any(target_os = "ios", target_os = "android"))
))]
pub use vellum_client::command::run;
pub use vellum_client::ffi;
use vellum_module_registry_client as _;
use vellum_module_registry_rules as _;
