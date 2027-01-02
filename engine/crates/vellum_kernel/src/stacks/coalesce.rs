//! Coalescing identical battlefield token slots in [`crate::Large`] states.
//!
//! Implements: none. Reclaims duplicate token slots while preserving observable timestamps.

use crate::bitboard::Bitboard;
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
        let excluded = self.named_to_a_merge();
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

    /// The objects that something in the state names apart from what it says of the object itself,
    /// which [`State::signature`] compares. Two tokens don't merge while either is named: the
    /// record would then name both, or lose the one it named.
    ///
    /// The pattern names every field of the state, so a new field doesn't compile until it says
    /// here how a merge tells two tokens apart by it.
    fn named_to_a_merge(&self) -> Bitboard<L::Slot> {
        let State {
            // The signature compares these.
            objects: _,
            derived: _,
            trackers: _,
            counters: _,
            keyed: _,
            // The signature compares what they say of an object, and `named` has what they name
            // beside it.
            effects: _,
            memos: _,
            stack: _,
            triggers: _,
            delayed: _,
            carried_objects: _,
            // Named by the abilities that triggered on the event in progress.
            fired_together,
            // A permanent that lends an ability is named by the row for it.
            grants: _,
            // Follow the object: its place among the permanents, and how many it is.
            zones: _,
            battlefield: _,
            base_pt: _,
            stacked: _,
            // Everyone knows a face-up token on the battlefield, and no other merges.
            knowledge: _,
            phased_out: _,
            // The tokens that share damage are targets of an entry on the stack.
            stack_damage: _,
            captured_words: _,
            // No question is open as tokens merge.
            pending: _,
            // Objects that have left. What they remember of a permanent is a memo.
            last_known: _,
            departed_spells: _,
            // Found with the layer results, which a merge changes for no object. A permanent that
            // reaches past the battlefield is no token that merges.
            listening: _,
            replacing: _,
            static_rules: _,
            elsewhere: _,
            layer_inputs: _,
            states_due: _,
            flags: _,
            // About the players, the turn or the game, and no object.
            turn: _,
            budgets: _,
            outcome: _,
            profile: _,
            rng: _,
            repeats: _,
            turn_plan: _,
            sideboard_taken: _,
            subgame_turns: _,
            restarted_turns: _,
            player_counters: _,
            player_marks: _,
            turns_begun: _,
            seating: _,
            // Mana in a pool may name the permanent that made it.
            players,
            // Cards in their own zones, which no token is in.
            command: _,
            ante: _,
            // Whole states, of another game or of this one before a cast.
            outer: _,
            before_cast: _,
            cast_raised: _,
        } = self;
        let makers = (players.iter())
            .flat_map(|player| player.remembered.iter())
            .filter_map(|mana| mana.maker)
            .map(|maker| maker.slot)
            .collect();
        let lenders = (self.grant_rows().iter())
            .filter_map(|row| row.lender())
            .collect();
        self.named() | self.named_by_effects() | fired_together.names() | makers | lenders
    }
}
