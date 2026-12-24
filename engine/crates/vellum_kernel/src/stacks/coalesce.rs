//! Coalescing identical battlefield token slots in [`crate::Large`] states.
//!
//! Implements: none. Reclaims duplicate token slots while preserving observable timestamps.

use crate::layout::{Layout, Queue, Table};
use crate::state::State;

use super::{MAX_MULTIPLICITY, StackedSet, TokenMultiplicity};

/// How a battlefield token slot may coalesce with another identical token slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenMerge {
    /// Do not merge this token with any other slot.
    None,
    /// Merge only with a token slot that has the same timestamp.
    SameTimestamp,
    /// Merge with any identical token slot regardless of timestamp, for tokens whose
    /// timestamp is unobservable (no static layer abilities and not a World permanent).
    AnyTimestamp,
}

impl<L: Layout> State<L> {
    /// Merges un-named, face-up battlefield token slots accepted by `may_stack` with identical
    /// [`State::signature`] and timestamp by summing their multiplicities (capped at
    /// [`MAX_MULTIPLICITY`]) and reclaiming the duplicate slots via [`State::cease_to_exist`]
    /// without firing zone-leave events.
    pub fn coalesce_token_stacks(&mut self, mut may_stack: impl FnMut(&Self, L::Slot) -> bool) {
        self.coalesce_tokens(|state, slot| {
            if may_stack(state, slot) {
                TokenMerge::SameTimestamp
            } else {
                TokenMerge::None
            }
        });
    }

    /// Merges un-named, face-up battlefield token slots according to `policy` by summing their
    /// multiplicities (capped at [`MAX_MULTIPLICITY`]) and reclaiming duplicate slots via
    /// [`State::cease_to_exist`] without firing zone-leave events.
    pub fn coalesce_tokens(&mut self, mut policy: impl FnMut(&Self, L::Slot) -> TokenMerge) {
        if !L::Multiplicity::SUPPORTED || self.flags.derived_dirty {
            return;
        }
        let mut excluded = self.named();
        for row in self.grant_rows() {
            if let Some(lender) = row.lender() {
                excluded.insert(lender);
            }
        }
        let mut eligible: Vec<(L::Slot, TokenMerge)> = Vec::new();
        for &slot in self.battlefield.iter() {
            let o = self.object(slot);
            if o.is_token()
                && !o.face.is_face_down()
                && o.attached_to.is_none()
                && !excluded.contains(slot)
            {
                let mode = policy(self, slot);
                if mode != TokenMerge::None {
                    eligible.push((slot, mode));
                }
            }
        }
        if eligible.len() < 2 {
            return;
        }

        // Phase 1: identify (keep, dup) pairs while derived characteristics are intact.
        let mut merges: Vec<(L::Slot, L::Slot)> = Vec::new();
        let mut keepers: Vec<(L::Slot, TokenMerge)> = Vec::new();
        for &(slot, mode) in &eligible {
            let ts = self.object(slot).timestamp;
            let sig = self.signature(slot);
            let matched = keepers.iter().copied().find(|&(k, k_mode)| {
                let ts_ok = (mode == TokenMerge::AnyTimestamp
                    && k_mode == TokenMerge::AnyTimestamp)
                    || self.object(k).timestamp == ts;
                ts_ok && self.signature(k) == sig
            });
            if let Some((keep, _)) = matched {
                if self.object(slot).incarnation < u16::MAX {
                    merges.push((keep, slot));
                }
            } else {
                keepers.push((slot, mode));
            }
        }

        // Phase 2: apply merges and reclaim duplicate slots, keeping `derived` and the base
        // powers aligned.
        for (keep, dup) in merges {
            let sum = self
                .multiplicity(keep)
                .saturating_add(self.multiplicity(dup))
                .min(MAX_MULTIPLICITY);
            self.object_mut(keep).multiplicity =
                L::Multiplicity::of(sum).expect("merged stack multiplicity >= 2");
            if sum > 1 {
                self.stacked.insert(keep);
            }
            let bf_idx = self.battlefield_position(dup);
            let bf_len = self.battlefield.len();
            self.cease_to_exist(dup)
                .expect("duplicate token incarnation checked below u16::MAX");
            if let Some(i) = bf_idx {
                self.derived.as_mut_slice().copy_within((i + 1)..bf_len, i);
                self.merge_base_power(i);
            }
            self.flags.derived_dirty = false;
        }
    }
}
