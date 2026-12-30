//! A landing whose request to the hub or push to the remote got no answer.
//!
//! No answer is not a refusal: the request may have been carried out. A read is safe to send
//! again, and whoever sends it does so for a bounded time (for a cloud session's read of its
//! regression checks, see `crate::cloud_hub`). A push is never sent again. The landing reads the
//! integration branch instead, and lands when the branch holds its commit. Otherwise its record
//! stays `pushing`, and the ticket's next landing or the daemon's sender looks again (see
//! `super::resolve`).
//!
//! The reply of a landing that ends this way says at which stage, what is kept and what to do.
//! Its `land-refusal` record keeps the stage.

use std::path::Path;

use serde_json::json;

use ignite_core::ids::Commit;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::traits::{Error, Push, Result};

use super::{Landing, Stop, line, render, short};
use crate::server::{Context, error_reply};
use crate::steps;

/// The key, in the JSON of the reply, of the stage at which a landing got no answer.
pub(super) const FAILED_AT: &str = "failed_at";

/// How many times the integration branch is read after a push that got no answer. The landing
/// holds the branch's lease meanwhile.
pub(super) const CONFIRM_TRIES: u32 = 3;

/// The pause before the second of those reads; each later one is one pause longer.
const CONFIRM_PAUSE_S: f64 = 2.0;

const LAND_AGAIN: &str = "run `ignite land` again once the hub and the remote answer; if it ends \
                          the same way, `ignite release` with a note that holds these lines";

/// The reply of a landing that ends with `error` while `stage`, a read before its push. An
/// `error` that is an answer gets the usual reply.
#[allow(clippy::unnecessary_box_returns)]
pub(super) fn read(error: &Error, stage: &str) -> Stop {
    let Error::Unreachable(why) = error else {
        return Box::new(error_reply(error));
    };
    let kept = "nothing was pushed; your commits and the checks that passed are kept";
    with_state(error, stage, &format!("{stage}: {why}"), kept, LAND_AGAIN)
}

/// [`read`] for a read of the git remote, whose address Git's error can hold. The record gets the
/// stage alone.
#[allow(clippy::unnecessary_box_returns)]
pub(super) fn remote_read(error: &Error, stage: &str) -> Stop {
    let mut reply = read(error, stage);
    if matches!(error, Error::Unreachable(_)) {
        note_stage(&mut reply, stage);
    }
    reply
}

/// Has the landing's record keep `stage` as where `reply` got no answer.
pub(super) fn note_stage(reply: &mut Reply, stage: &str) {
    reply.json = Some(json!({ "text": reply.text, FAILED_AT: stage }));
}

/// The reply of a landing whose push of `commit` ended with `error` and was not found on the
/// integration branch.
#[allow(clippy::unnecessary_box_returns)]
pub(super) fn push(ctx: &Context, commit: &Commit, error: &Error) -> Stop {
    if !matches!(error, Error::Unreachable(_)) {
        return Box::new(error_reply(error));
    }
    let staging = &ctx.config.repository.staging;
    let stage = format!("pushing {} to {staging}", short(commit));
    let kept = "the push may still have landed; the landing record holds its commit";
    let next = format!(
        "run `ignite land` again: it first looks for the commit on {staging}, and closes the \
         ticket without a second push if it is there"
    );
    with_state(error, &stage, &stage, kept, &next)
}

#[allow(clippy::unnecessary_box_returns)]
fn with_state(error: &Error, stage: &str, recorded: &str, kept: &str, next: &str) -> Stop {
    let mut reply = error_reply(error);
    debug_assert_eq!(reply.exit, Exit::Unreachable);
    let lines = [line("at", stage), line("kept", kept), line("next", next)];
    reply.text = format!("{}\n{}", reply.text, render(&lines));
    note_stage(&mut reply, recorded);
    Box::new(reply)
}

impl Landing {
    /// Pushes `commit` from `path` to the integration branch, once. When no answer arrives and
    /// the branch then holds the commit, the push landed. When the branch cannot be read or does
    /// not hold it, the error says which.
    pub(super) fn push_once(&self, ctx: &Context, path: &Path, commit: &Commit) -> Result<Push> {
        let staging = &ctx.config.repository.staging;
        let why = match ctx.git.push(path, commit, staging) {
            Err(Error::Unreachable(why)) => why,
            answered => return answered,
        };
        steps::step(format!(
            "looking for {} on {staging}, as its push got no answer",
            short(commit)
        ));
        let mut tries = 1;
        let seen = loop {
            let holds = |tip| ctx.git.is_ancestor(commit, &tip);
            match ctx.git.tip(staging).and_then(holds) {
                Ok(true) => {
                    let commit = commit.clone();
                    return Ok(Push::Pushed { commit });
                }
                Ok(false) => break "did not hold the commit when read after it".to_owned(),
                Err(error) if tries >= CONFIRM_TRIES || error.access_refused() => {
                    break format!("could not be read after it either: {error}");
                }
                Err(_) => (self.pause)(CONFIRM_PAUSE_S * f64::from(tries)),
            }
            tries += 1;
        };
        Err(Error::Unreachable(format!("{why}; {staging} {seen}")))
    }
}
