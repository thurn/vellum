//! A landing's gate on a base older than the tip ends at its first listing or build that fails.
//!
//! Such a gate cannot say whether the change is at fault, so the landing rebases onto the tip
//! and gates again (see `crate::land::older_base`), and whatever else the gate would have done
//! is lost. On December 28, 2026 at 12:45 PM Pacific a pass of 941 seconds ended because the
//! `script` checks could not be listed, after building `rust-tests` for 338 of them.
//!
//! The listings, builds and checks still going are ended as the listing is when a lint check
//! fails (see `steps/leave.rs`). What they would have reported is no fault of anything.

use std::sync::atomic::Ordering;

use super::{OpenTree, drain};
use crate::server::Context;
use crate::steps::leave;

impl OpenTree {
    /// Notes that a listing or a build failed, which ends a gate that [`enter`] watches.
    pub(in crate::checks) fn halt(&self) {
        if let Some(halt) = &self.halt {
            halt.store(true, Ordering::SeqCst);
        }
    }

    /// Whether a fault has ended this gate.
    pub(in crate::checks) fn halted(&self) -> bool {
        (self.halt.as_ref()).is_some_and(|halt| halt.load(Ordering::SeqCst))
    }
}

/// `ctx` for the gate of `tree`, whose commands and builds end once [`OpenTree::halt`] is
/// called, if the gate ends at a fault at all. The builds are watched until the guard drops.
pub(super) fn enter(ctx: &Context, tree: &OpenTree) -> (Context, Option<leave::Entered>) {
    match &tree.halt {
        Some(halt) => (
            drain::ending(ctx, halt),
            Some(leave::enter(std::slice::from_ref(halt))),
        ),
        None => (ctx.clone(), None),
    }
}
