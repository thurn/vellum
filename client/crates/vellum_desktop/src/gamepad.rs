//! The installed host's controller reader: `vellum_gamepad`, which the developer host
//! (`vellum_host`) shares. The window loop receives each event and passes it to the library as
//! a `VellumPadEvent` (`event.rs`).

mod event;

pub use vellum_gamepad::Gamepad;
pub use vellum_pad::{NavPhase, PadButton, PadDirection, PadEvent, PadMove, PadStick};
