//! Blocks with a creature that costs mana of its own to block with
//! ([`crate::state::RuleKind::CombatCostOn`]), as "Enchanted creature can't attack or block unless
//! its controller pays {3}." says, beside creatures that block for free.
//!
//! A player decides which of those costs to pay (see [CR 509.1c]): "If a creature can't block unless
//! a player pays a cost, that player is not required to pay that cost, even if blocking with that
//! creature would increase the number of requirements being obeyed." So a declaration must obey as
//! many requirements as any that pays for no other creature. Each set of creatures the player could
//! pay for is solved as a board of its own, on which only they and the free creatures can still be
//! declared, and a pick is offered when a legal declaration on one of those boards has it.
//!
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Blocker search helper for `combat::requirements`.

use super::BlockBoard;
use crate::bitboard::Bitboard;
use crate::combat::block_cost;
use crate::continuous::combat_rules::{combat_cost_on, combat_cost_on_possible};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// How many creatures with a cost of their own are tried in every combination. Any more are each
/// tried alone beside the free ones, so a board with more never offers an illegal block but can
/// leave out one that needs two of them.
const COMBINED: usize = 6;

/// The undeclared creatures `player` could block with only by paying mana for that creature. One
/// test in a game whose cards have no such cost.
#[inline]
pub(super) fn costing<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    if combat_cost_on_possible(t) {
        costing_now(s, t, player)
    } else {
        Bitboard::EMPTY
    }
}

#[cold]
#[inline(never)]
fn costing_now<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    (s.battlefield().iter().copied())
        .filter(|&slot| {
            s.controller(slot) == player
                && !s.object(slot).is_tapped()
                && !s.object(slot).is_blocking()
                && combat_cost_on(s, t, slot).map_or(true, |cost| !cost.is_zero())
        })
        .collect()
}

impl<L: Layout> BlockBoard<L> {
    /// Whether the declaration may end now, and the creatures of `able` that may be declared next.
    pub(in crate::combat::requirements) fn options(
        &self,
        s: &State<L>,
        t: &GameTable,
        able: Bitboard<L::Slot>,
    ) -> (bool, Bitboard<L::Slot>) {
        if !combat_cost_on_possible(t) {
            return self.options_within(s, t, able);
        }
        let mut done = false;
        let mut kept = Bitboard::EMPTY;
        self.each_paid_board(s, t, &mut |board, paying| {
            let able = able.filter(|slot| !board.unpaid.contains(slot));
            let (ends, picks) = board.options_within(s, t, able);
            // Ending now pays for no creature that is not declared.
            done |= paying.is_empty() && ends;
            kept |= picks;
        });
        (done, kept)
    }

    /// The attackers of `attackers` that the chosen `blocker` may block.
    pub(in crate::combat::requirements) fn targets(
        &self,
        s: &State<L>,
        t: &GameTable,
        blocker: L::Slot,
        attackers: Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        if !combat_cost_on_possible(t) {
            return self.targets_within(s, t, blocker, attackers);
        }
        let mut kept = Bitboard::EMPTY;
        self.each_paid_board(s, t, &mut |board, _| {
            // The blocks of this creature that obey the most requirements are legal only if it
            // was a legal pick on this board.
            let pick = Bitboard::single(blocker);
            if !board.unpaid.contains(blocker)
                && board.options_within(s, t, pick).1.contains(blocker)
            {
                kept |= board.targets_within(s, t, blocker, attackers);
            }
        });
        kept
    }

    /// Calls `visit` with the board of each set of [`BlockBoard::unpaid`] creatures that the player
    /// can pay for beside the blockers declared, and with that set: first the empty one.
    #[cold]
    #[inline(never)]
    fn each_paid_board(
        &self,
        s: &State<L>,
        t: &GameTable,
        visit: &mut dyn FnMut(&Self, Bitboard<L::Slot>),
    ) {
        let costing: Vec<L::Slot> = (s.battlefield().iter().copied())
            .filter(|&slot| self.unpaid.contains(slot))
            .collect();
        let (combined, alone) = costing.split_at(costing.len().min(COMBINED));
        let sets = (0..1u32 << combined.len()).map(|set| {
            (combined.iter().enumerate())
                .filter(|&(i, _)| set & (1 << i) != 0)
                .map(|(_, &slot)| slot)
                .collect::<Bitboard<L::Slot>>()
        });
        for paying in sets.chain(alone.iter().map(|&slot| Bitboard::single(slot))) {
            let Some(most) = block_cost::most_beside(s, t, self.player, paying) else {
                continue;
            };
            let mut board = self.clone();
            board.unpaid = self.unpaid.filter(|slot| !paying.contains(slot));
            board.limit = self.limit.min(most);
            visit(&board, paying);
        }
    }
}
