//! `join_finished`, which the multiplayer guest sends from its own threads, where the feed's
//! [`super::Hooks`] cannot be reached.

use std::sync::{Arc, Mutex, PoisonError, Weak};

use vellum_telemetry::{Event, Telemetry};

/// The telemetry of the run that [`super::Hooks::start`] began last.
static TELEMETRY: Mutex<Weak<Telemetry>> = Mutex::new(Weak::new());

/// Sends the joins that end from now on to `telemetry`.
pub(super) fn start(telemetry: Option<&Arc<Telemetry>>) {
    if let Some(telemetry) = telemetry {
        *TELEMETRY.lock().unwrap_or_else(PoisonError::into_inner) = Arc::downgrade(telemetry);
    }
}

/// Records how a join ended. It does nothing when the run has no telemetry, and the consent
/// switches apply as to every event.
pub(crate) fn join_finished(event: &Event) {
    let telemetry = TELEMETRY
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .upgrade();
    if let Some(telemetry) = telemetry {
        telemetry.record(event);
    }
}
