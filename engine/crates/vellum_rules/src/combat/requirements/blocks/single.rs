//! Completions when only one attacker has a requirement or a blocking minimum.
//!
//! Implements: none. Counts completions for the blocker requirements solver.

use super::{BlockBoard, TrackedAttacker};
use crate::bitboard::Bitboard;
use crate::card::Types;
use crate::continuous::rule_change;
use crate::ids::SlotId;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// All possible new blocks of the one attacker whose blocker count matters.
pub(super) struct SingleAttacker<S: SlotId> {
    slot: S,
    rule: TrackedAttacker,
    declared: Bitboard<S>,
    available: Bitboard<S>,
    multiple: Bitboard<S>,
    /// The declared blockers of `multiple` that can block only one attacker more.
    last: Bitboard<S>,
    limit: u32,
    declared_count: u32,
    available_count: u32,
    free_count: u32,
}

impl<S: SlotId> SingleAttacker<S> {
    #[cold]
    #[inline(never)]
    pub(super) fn of<L: Layout<Slot = S>>(
        board: &BlockBoard<L>,
        s: &State<L>,
        t: &GameTable,
    ) -> Option<Self> {
        let [(slot, rule)] = board.tracked.as_slice() else {
            return None;
        };
        let slot = *slot;
        // A requirement to block, or to block one attacker, sets one blocker apart from the
        // others, which this count of interchangeable blockers can't say.
        if board.has_alone_rule
            || !board.pairs.is_empty()
            || !board.groups.is_empty()
            || !board.any.is_empty()
        {
            return None;
        }
        let defending = s.defending_players();
        let multiple_possible = rule_change::multiple_blocks_possible(t);
        let mut available = Bitboard::EMPTY;
        let mut multiple = Bitboard::EMPTY;
        let mut last = Bitboard::EMPTY;
        for (blocker, derived) in s.permanents_with_derived() {
            let o = s.object(blocker);
            if crate::combat::tapped_bars_block(s, t, blocker)
                || (!o.is_blocking()
                    && (!defending.contains(derived.controller)
                        || !derived.types.contains(Types::CREATURE)))
                || o.blocks(slot)
                || board.unpaid.contains(blocker)
                || rule_change::cant_block(s, t, blocker)
            {
                continue;
            }
            // An undeclared blocker of several has blocks left after its first.
            let more = if multiple_possible {
                rule_change::more_blocks(s, t, blocker)
            } else {
                0
            };
            let can_block_more = more > 0;
            if (!o.is_blocking() || can_block_more) && board.may_block(s, t, blocker, slot) {
                if !o.is_blocking() {
                    available.insert(blocker);
                }
                if can_block_more {
                    multiple.insert(blocker);
                }
                if more == 1 && o.is_blocking() {
                    last.insert(blocker);
                }
            }
        }
        let declared = board.declared;
        // Each token of a stack blocks as a creature of its own, if it is paid for where this
        // attacker costs something.
        let pays =
            |payer: &&(S, Bitboard<S>)| available.contains(payer.0) && payer.1.contains(slot);
        let paid = board.paid.iter().filter(pays).count() as u64;
        let others = available.filter(|other| {
            !(board.paid.iter()).any(|payer| payer.0 == other && payer.1.contains(slot))
        });
        let count =
            |slots, beside| u32::try_from(s.each_token(slots).count() + beside).unwrap_or(u32::MAX);
        Some(Self {
            slot,
            rule: rule.clone(),
            declared,
            available,
            multiple,
            last,
            limit: u32::from(board.limit),
            declared_count: count(declared, 0),
            available_count: count(others, paid),
            free_count: count(declared & multiple, 0),
        })
    }

    /// Under [CR 509.1c], an assignment that obeys fewer than "the maximum possible number of
    /// requirements that could be obeyed without disobeying any restrictions" is illegal.
    /// With one tracked attacker, every other block can be left out unless it is the proposed
    /// pick. Add as many blocks of that attacker as the limit allows. A blocker that can block
    /// again uses no additional place.
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    #[cold]
    #[inline(never)]
    pub(super) fn best(&self, extra: Option<(S, S)>) -> Option<u32> {
        let mut declared = self.declared_count;
        let mut available = self.available_count;
        let mut free = self.free_count;
        let mut forced = u32::from(self.rule.already);
        if let Some((blocker, attacker)) = extra {
            if !self.declared.contains(blocker) {
                declared += 1;
                if self.available.contains(blocker) {
                    available -= 1;
                    free += u32::from(self.multiple.contains(blocker));
                }
            }
            if attacker == self.slot {
                forced += 1;
                free -= u32::from(self.multiple.contains(blocker));
            } else {
                // That block was the last it could add, so it can't block the tracked one too.
                free -= u32::from(self.last.contains(blocker));
            }
        }
        let remaining = self.limit.checked_sub(declared)?;
        // No more creatures may block it than its maximum (see CR 509.1b).
        let maximum = u32::from(self.rule.maximum);
        if forced > maximum {
            return None;
        }
        let possible = (forced + free + available.min(remaining)).min(maximum);
        if possible < u32::from(self.rule.minimum) {
            return (forced == 0).then_some(0);
        }
        let most = self
            .rule
            .obeyed(u16::try_from(possible).unwrap_or(u16::MAX));
        // One blocker alone may obey more than all that could block it.
        let one = if forced <= 1 && possible >= 1 && self.rule.minimum <= 1 {
            self.rule.obeyed(1)
        } else {
            0
        };
        Some(most.max(one))
    }
}
