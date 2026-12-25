//! What a permanent was doing, and what was on it, as it left the battlefield, in one byte.
//!
//! Implements: none. Stores snapshots requested by the rules.

use super::LastKnown;
use crate::layout::{Layout, Queue as _};
use crate::object::ObjectRef;
use crate::state::State;

/// Whether the permanent of a [`LastKnown`] row was attacking and whether it was modified, in
/// the byte a `bool` of whether it was attacking took: a row that says only that hashes as it
/// did with the `bool`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Standing(u8);

impl Standing {
    /// It was an attacking creature (see CR 508.1k): "It remains an attacking creature until
    /// it’s removed from combat or the combat phase ends, whichever comes first."
    pub const ATTACKING: Standing = Standing(1 << 0);
    /// It was modified (see CR 700.9): "A permanent is modified if it has one or more counters
    /// on it (see rule 122), if it is equipped (see rule 301.5), or if it is enchanted by an
    /// Aura that is controlled by that permanent’s controller".
    pub const MODIFIED: Standing = Standing(1 << 1);

    /// `flag` if `on`, else none.
    #[inline]
    #[must_use]
    pub const fn when(on: bool, flag: Standing) -> Standing {
        if on { flag } else { Standing(0) }
    }
}

impl<L: Layout> LastKnown<L> {
    /// Whether it was an attacking creature as it left.
    #[inline]
    pub fn was_attacking(&self) -> bool {
        self.standing.0 & Standing::ATTACKING.0 != 0
    }

    /// Whether it was modified as it left. Kept only of what a cost sacrificed, in a game
    /// with a card that asks ([`crate::table::Capability::ReadsModified`]).
    #[inline]
    pub fn was_modified(&self) -> bool {
        self.standing.0 & Standing::MODIFIED.0 != 0
    }
}

impl<L: Layout> State<L> {
    /// Says in the row of `object`, a permanent still on the battlefield, whether it is
    /// modified. Nothing without a row.
    pub fn note_modified(&mut self, object: ObjectRef<L>, modified: bool) {
        let row = (self.last_known.as_mut_slice().iter_mut()).find(|row| row.object() == object);
        if let Some(row) = row {
            let attacking = row.standing.0 & Standing::ATTACKING.0;
            row.standing = Standing(attacking | Standing::when(modified, Standing::MODIFIED).0);
        }
    }
}
