//! Dandân draws nothing of its own on the table. It registers the words that name its mode.

use vellum_module_client::{ClientRegistration, ModuleWords};

/// Typed messages from this module's Fluent files.
pub mod words {
    use vellum_module_client as message_api;

    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}

pub static REGISTRATION: ClientRegistration = ClientRegistration {
    words: Some(ModuleWords {
        module: "dandan",
        files: words::files,
    }),
    ..ClientRegistration::new("dandan")
};
