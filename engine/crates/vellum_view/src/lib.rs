//! What a game shows the player: the `PlayerView` a seat's observation becomes
//! ([`protocol`]), the prompts that ask for its decisions ([`prompt`]), the animation script
//! of an update ([`script`]), the previews of a choice's outcome ([`preview`]), the payment
//! Auto Pay takes ([`auto_pay`]) and the card records those views link ([`card_records`]).
//!
//! These modules are most of the session's source and depend only on the engine, so they are a
//! crate of their own: an edit to the session's threads, saves or replays no longer compiles
//! them again.

// Counts say which tokens of a stack they count. This crate's own `clippy.toml` lists only those
// methods. The test build of this file (`view_unit`) reads `engine/clippy.toml`, which refuses
// more, so it is left out.
#![cfg_attr(not(test), deny(clippy::disallowed_methods))]

pub mod auto_pay;
pub mod card_records;
pub mod preview;
pub mod prompt;
pub mod protocol;
pub mod script;

pub use protocol::Status;

/// The English words the agent's reports name its candidates in: the reports are the AI's own
/// view, which no player reads in another language.
pub fn english() -> &'static vellum_words::Words {
    static ENGLISH: std::sync::LazyLock<vellum_words::Words> =
        std::sync::LazyLock::new(vellum_words::Words::english);
    &ENGLISH
}
