//! The session thread's panic-containing loop.
//!
//! A panic in [`Session::begin`], [`Session::run`] or [`Session::save_bug`] is caught here so the
//! session thread stays alive. On a panic, the panic is written to the journal, the client is told
//! with `Input::Failure(Failure::GameStopped)`, the broken session is dropped, and `make` builds a
//! fresh session on the same thread without calling `begin`. The rebuilt session starts with no
//! game, and the player can resume the newest unfinished game with the notice's Resume button.

use std::any::Any;
use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;

use app_client::{Failure, Input};
use serde_json::json;
use vellum_host::Inbox;
use vellum_session::journal;
use vellum_update::{RecoveryMarker, RecoveryReason};

use super::{Session, SharedSessions, Work};

/// Runs the session loop on the session thread, rebuilding the session with `make` after any
/// panic in `begin`, `run` or `save_bug`. Each command handled takes one from `awaiting` once
/// its reply is in the inbox (`Commands::awaiting_reply`).
pub(super) fn run<S: Session>(
    mut make: impl FnMut() -> S,
    commands: Receiver<Work>,
    inbox: &Inbox,
    shared: &SharedSessions,
    awaiting: &AtomicUsize,
) {
    let mut seen_panics: HashSet<(String, usize)> = HashSet::new();
    let mut session = Some(make());
    shared.attach(session.as_ref());
    let began = catch_unwind(AssertUnwindSafe(|| {
        session.as_mut().expect("session built").begin();
    }));
    if let Err(payload) = began
        && !recover(
            &mut session,
            &mut make,
            &mut seen_panics,
            inbox,
            shared,
            "begin",
            &*payload,
        )
    {
        shared.attach(None::<&S>);
        return;
    }
    for work in commands {
        let command = matches!(work, Work::Command(_));
        let step = match &work {
            Work::Command(_) => "run",
            Work::Bug(_) => "save_bug",
            Work::StartScreenReady => "start_screen_ready",
        };
        let answer = catch_unwind(AssertUnwindSafe(|| {
            let session = session.as_mut().expect("session built");
            match work {
                Work::Command(command) => Some(Input::Reply(session.run(*command))),
                Work::Bug(job) => Some(Input::BugSaved(session.save_bug(*job))),
                Work::StartScreenReady => {
                    session.start_screen_ready();
                    None
                }
            }
        }));
        match answer {
            Ok(None) => {}
            Ok(Some(input)) => {
                if !inbox.send(input) {
                    break;
                }
            }
            Err(payload) => {
                if !recover(
                    &mut session,
                    &mut make,
                    &mut seen_panics,
                    inbox,
                    shared,
                    step,
                    &*payload,
                ) {
                    break;
                }
            }
        }
        if command {
            awaiting.fetch_sub(1, Ordering::SeqCst);
        }
    }
    shared.attach(None::<&S>);
    if let Some(mut session) = session {
        let _ = catch_unwind(AssertUnwindSafe(|| session.end()));
    }
}

/// Journals a panic from `step`, records the decision index for repeated-panic detection, tells
/// the client the game stopped (or `Failure::RepeatedPanic` on a second panic at the same
/// decision index in the same game, after writing `recovery.json`), drops the broken session,
/// and builds a fresh one without calling `begin`. Returns `false` if the inbox is closed.
fn recover<S: Session>(
    session: &mut Option<S>,
    make: &mut impl FnMut() -> S,
    seen_panics: &mut HashSet<(String, usize)>,
    inbox: &Inbox,
    shared: &SharedSessions,
    step: &str,
    payload: &(dyn Any + Send),
) -> bool {
    let message = panic_message(payload);
    let panic_point = catch_unwind(AssertUnwindSafe(|| {
        session.as_ref().and_then(Session::panic_point)
    }))
    .ok()
    .flatten();
    let recovery_dir = catch_unwind(AssertUnwindSafe(|| {
        session
            .as_ref()
            .and_then(Session::recovery_data_dir)
            .map(std::path::Path::to_path_buf)
    }))
    .ok()
    .flatten();
    let repeated = panic_point
        .as_ref()
        .is_some_and(|point| !seen_panics.insert(point.clone()));
    if repeated && let (Some((game, index)), Some(dir)) = (&panic_point, &recovery_dir) {
        let marker = RecoveryMarker::new(
            RecoveryReason::RepeatedPanic,
            format!("repeated panic at decision {index} in {game}: {message}"),
            env!("VELLUM_COMMIT"),
        );
        let _ = marker.write(dir);
    }
    journal::error(
        "session",
        if repeated {
            "the session thread panicked again at the same decision index"
        } else {
            "the session thread panicked and was restarted"
        },
        json!({
            "step": step,
            "panic": message,
            "repeated": repeated,
            "decision": panic_point.as_ref().map(|(_, index)| *index),
        }),
    );
    shared.attach(None::<&S>);
    // Drop the broken session before rebuilding so any files or locks it held are released.
    let broken = session.take();
    let _ = catch_unwind(AssertUnwindSafe(|| drop(broken)));
    let failure = if repeated {
        Failure::RepeatedPanic
    } else {
        Failure::GameStopped
    };
    if !inbox.send(Input::Failure(failure)) {
        return false;
    }
    let fresh = make();
    shared.attach(Some(&fresh));
    *session = Some(fresh);
    true
}

fn panic_message(payload: &(dyn Any + Send)) -> &str {
    if let Some(message) = payload.downcast_ref::<&str>() {
        message
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message
    } else {
        "no message"
    }
}
