//! The developer host's controller reader: `vellum_gamepad`, which the installed host
//! (`vellum_desktop`) shares, sending each event through the host's `Inbox`.

use app_client::Input;
use kit_base::data::input::Pad;
use kit_ui::input::{Input as DeviceInput, PadEvent};
use vellum_gamepad::Tuning;
pub use vellum_gamepad::{
    Gamepad, GilrsSource, PadAxis, PadClock, PadId, PadSource, RawPadEvent, SystemClock,
};

use crate::Inbox;
use crate::threads::interactive_thread;

/// Starts the controller thread on the interactive scheduling class. If `gilrs` cannot
/// initialize, the thread exits quietly without failing window startup.
#[must_use]
pub fn start(inbox: Inbox, pad: Pad) -> Gamepad {
    Gamepad::start_with(sender(inbox), tuning(pad), true, SystemClock::new(), || {
        interactive_thread();
        GilrsSource::new()
    })
}

/// The reader's `send` function for `inbox`: each event becomes `Input::Device`.
pub fn sender(inbox: Inbox) -> impl Fn(PadEvent) -> bool + Send + 'static {
    move |event| inbox.send(Input::Device(DeviceInput::Pad(event)))
}

/// The reader's tuning, from `data/client/input.json`'s stick numbers.
#[must_use]
pub const fn tuning(pad: Pad) -> Tuning {
    Tuning {
        dead_zone: pad.dead_zone,
        hysteresis: pad.hysteresis,
        repeat_delay_ms: pad.repeat_delay_ms,
        repeat_interval_ms: pad.repeat_interval_ms,
    }
}
