//! Whether commits that reached `staging` after a failing check ran there may have fixed it, so
//! that the failure should not be filed as a regression yet.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::inputs::ChangedPaths;

use super::env::CheckVerdict;
use crate::server::Context;

/// The checks that one landing has already compared again because a commit changed a file inside
/// one of their input directories. Clones share the set.
///
/// Most inputs are directories, such as a crate's tree, and a check with broad inputs reads one
/// that nearly every commit changes. A landing that compared such a check again for each of
/// those commits would chase the tip and, in the end, run its whole gate again. So it does that
/// once for each check, and then files what the newer comparison finds.
#[derive(Clone, Default)]
pub(super) struct Doubted(Arc<Mutex<BTreeSet<CheckName>>>);

/// Whether the commits landed between `onto` and `current` may have fixed any check in
/// `confirmed`. A change of a file that is itself an input, a failed diff and a check with no
/// recorded inputs always count. A change inside an input directory counts the first time
/// `doubted` sees the check.
pub(super) fn may_have_fixed(
    ctx: &Context,
    onto: &Commit,
    current: &Commit,
    confirmed: &[&CheckVerdict],
    doubted: &Doubted,
) -> bool {
    let Ok(moved) = ctx.git.changed(onto, current) else {
        return true;
    };
    if moved.is_empty() {
        return false;
    }
    let moved = ChangedPaths::new(&moved);
    if confirmed.iter().any(|verdict| {
        verdict.inputs.is_empty() || verdict.inputs.iter().any(|input| moved.contains(input))
    }) {
        return true;
    }
    let mut doubted = doubted.0.lock().unwrap_or_else(PoisonError::into_inner);
    let mut first = false;
    for verdict in confirmed {
        if verdict.inputs.iter().any(|input| moved.holds_within(input)) {
            first |= doubted.insert(verdict.check.clone());
        }
    }
    first
}
