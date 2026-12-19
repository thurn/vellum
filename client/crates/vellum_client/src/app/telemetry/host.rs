//! The host that loaded this library, which every telemetry event and crash report names beside
//! the library's own commit, so that a fault in one host build can be told apart, and the phone
//! the host runs on, which the library cannot identify itself.

use std::sync::{Mutex, PoisonError};

use vellum_telemetry::facts::Facts;

/// The host as `vellum_client_new` read it from `VellumConfig`: its interface version
/// (`major << 16 | minor`, 0 from a host of minor 5 or lower or from no host) and its commit.
static HOST: Mutex<(u32, Option<String>)> = Mutex::new((0, None));

/// The device as a phone's host described it: its model and its memory in bytes (0 when not
/// said). A desktop host and a host of minor 14 or lower describe neither.
static DEVICE: Mutex<(Option<String>, u64)> = Mutex::new((None, 0));

/// Records the host that started the client.
pub(crate) fn set_host(interface: u32, commit: Option<String>) {
    *HOST.lock().unwrap_or_else(PoisonError::into_inner) = (interface, commit);
}

/// Records the device model and memory a phone's host passed, for every later event's
/// `device_model` and `memory_gb`.
pub fn set_device(model: Option<String>, memory_bytes: u64) {
    *DEVICE.lock().unwrap_or_else(PoisonError::into_inner) = (model, memory_bytes);
}

/// Sets the library's commit and update channel in `facts`, the host [`set_host`] recorded and
/// the device [`set_device`] recorded.
pub(super) fn set_build(facts: &mut Facts, commit: &str, channel: &str) {
    let (interface, host_commit) = HOST.lock().unwrap_or_else(PoisonError::into_inner).clone();
    facts.set_build(commit, channel);
    facts.set_host(interface, host_commit.as_deref());
    let (model, memory_bytes) = DEVICE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    facts.set_device(model.as_deref(), memory_bytes);
}
