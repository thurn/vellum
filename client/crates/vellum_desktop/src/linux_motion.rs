//! Reads the Linux reduce-motion preference (`vellum_preferences::gnome_reduce_motion`) on a
//! thread, because starting a process must not make a frame wait. Its answer reaches the event
//! loop as `UserEvent::ReduceMotion`.

use std::sync::atomic::{AtomicBool, Ordering};

use winit::event_loop::EventLoopProxy;

use crate::window::UserEvent;

/// What a reading is still in flight, so a burst of focus changes starts one process, not many.
static READING: AtomicBool = AtomicBool::new(false);

/// Reads the preference on a new thread and sends the answer to the event loop. Does nothing
/// while an earlier reading has not finished, and nothing is sent when `gsettings` is absent.
pub(crate) fn refresh(proxy: &EventLoopProxy<UserEvent>) {
    if READING.swap(true, Ordering::AcqRel) {
        return;
    }
    let proxy = proxy.clone();
    let spawned = std::thread::Builder::new()
        .name("motion".into())
        .spawn(move || {
            let reduced = vellum_preferences::gnome_reduce_motion();
            READING.store(false, Ordering::Release);
            if let Some(reduced) = reduced {
                let _ = proxy.send_event(UserEvent::ReduceMotion(reduced));
            }
        });
    if spawned.is_err() {
        READING.store(false, Ordering::Release);
    }
}
