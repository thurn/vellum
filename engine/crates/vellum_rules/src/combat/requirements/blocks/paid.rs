//! Blocks with a creature that costs mana of its own to block with
//! ([`crate::state::RuleKind::CombatCostOn`]), as "Enchanted creature can't attack or block unless
//! its controller pays {3}." says, beside creatures that block for free.
//!
//! A player decides which of those costs to pay (see [CR 509.1c]): "If a creature can't block unless
//! a player pays a cost, that player is not required to pay that cost, even if blocking with that
//! creature would increase the number of requirements being obeyed." So a declaration must obey as
//! many requirements as any that pays for no other creature. That compares whole declarations, so the
//! most requirements are counted with nothing declared, whatever has been picked since. Each set of
//! creatures the player could pay for is solved as a board of its own, on which only they and the
//! free creatures can still be declared, and a pick is offered when a legal declaration on one of
//! those boards has it. An attacker with menace may be blocked by two creatures that are both paid
//! for, so sets with more creatures than the pick needs are tried too.
//!
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Blocker search helper for `combat::requirements`.

use std::cell::RefCell;

use super::{BlockBoard, BlockPair};
use crate::bitboard::Bitboard;
use crate::combat::{block_cost, withdraw_blocks};
use crate::continuous::combat_rules::{combat_cost_on, combat_cost_on_possible};
use crate::continuous::layers;
use crate::engine::{collapse, interchangeable};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// More tokens of one stack than any player pays for.
const TOKENS: usize = 64;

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
                && !crate::combat::tapped_bars_block(s, t, slot)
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
    ) -> Result<(bool, Bitboard<L::Slot>), Full> {
        let Some(paying) = Paying::of(self, s, t)? else {
            return Ok(self.options_within(s, t, able));
        };
        let kept = able.filter(|blocker| {
            let targets = collapse(s, self.legal_targets(s, t, blocker));
            targets.any(|attacker| paying.allows((blocker, attacker)))
        });
        Ok((paying.can_finish(), kept))
    }

    /// The attackers of `attackers` that the chosen `blocker` may block.
    pub(in crate::combat::requirements) fn targets(
        &self,
        s: &State<L>,
        t: &GameTable,
        blocker: L::Slot,
        attackers: Bitboard<L::Slot>,
    ) -> Result<Bitboard<L::Slot>, Full> {
        Ok(match Paying::of(self, s, t)? {
            None => self.targets_within(s, t, blocker, attackers),
            Some(paying) => attackers.filter(|attacker| paying.allows((blocker, attacker))),
        })
    }

    /// How many tokens of the stack in `slot`, an undeclared blocker, are counted as blockers that may
    /// keep each other company: no more than any blocker asks for, and of a stack that costs mana
    /// of its own to block with, no more than are paid for.
    pub(super) fn tokens_for_company(&self, s: &State<L>, slot: L::Slot) -> u16 {
        /// More than any card asks for.
        const MOST: u64 = 8;
        let paid = self.paid.iter().filter(|&&payer| payer == slot).count() as u64;
        let tokens = s.multiplicity(slot).min(MOST);
        let tokens = if paid > 0 { tokens.min(paid) } else { tokens };
        u16::try_from(tokens).expect("no more than the constant above")
    }

    /// This board where the player pays for the creatures of `paid` and for no other undeclared
    /// one, of those in `unpaid`.
    fn paying_for(&self, unpaid: Bitboard<L::Slot>, paid: &Paid<L>) -> Self {
        Self {
            unpaid: unpaid.filter(|slot| !paid.creatures.contains(&slot)),
            paid: paid.creatures.clone(),
            limit: self.limit.min(paid.most),
            ..self.clone()
        }
    }
}

/// A declaration in which some creature costs mana of its own to block with.
struct Paying<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    /// The declaration so far.
    now: &'a BlockBoard<L>,
    /// The same with nothing declared, and the state it is read from where that is another.
    none: BlockBoard<L>,
    none_state: Option<State<L>>,
    /// The undeclared creatures that would have to be paid for, each token of a stack by itself.
    others: Vec<L::Slot>,
    /// The sets of them looked at.
    seen: RefCell<Vec<Paid<L>>>,
}

/// A set of undeclared creatures that the player can pay for beside those declared.
#[derive(Clone)]
struct Paid<L: Layout> {
    creatures: Vec<L::Slot>,
    /// The most creatures that can block with these among them.
    most: u16,
    /// The most requirements a legal declaration obeys that pays for these, or some of them, beside
    /// the declared creatures that cost mana.
    goal: u32,
}

impl<'a, L: Layout> Paying<'a, L> {
    /// The declaration of `now`, or `None` where no creature in it or left to declare costs mana of
    /// its own. One test in a game whose cards have no such cost.
    #[inline]
    fn of(now: &'a BlockBoard<L>, s: &'a State<L>, t: &'a GameTable) -> Result<Option<Self>, Full> {
        if combat_cost_on_possible(t) {
            Self::in_force(now, s, t)
        } else {
            Ok(None)
        }
    }

    #[cold]
    #[inline(never)]
    fn in_force(
        now: &'a BlockBoard<L>,
        s: &'a State<L>,
        t: &'a GameTable,
    ) -> Result<Option<Self>, Full> {
        let costs = |slot| combat_cost_on(s, t, slot).map_or(true, |cost| !cost.is_zero());
        if now.unpaid.is_empty() && !now.declared.any(costs) {
            return Ok(None);
        }
        let none_state = if now.declared.is_empty() {
            None
        } else {
            let mut none = s.clone();
            withdraw_blocks(&mut none, now.player);
            layers::refresh(&mut none, t, &mut Sink::default())?;
            Some(none)
        };
        let none = BlockBoard::of(none_state.as_ref().unwrap_or(s), t, now.player);
        let tokens = |slot| usize::try_from(s.multiplicity(slot)).unwrap_or(TOKENS);
        let others = (s.battlefield().iter().copied())
            .filter(|&slot| now.unpaid.contains(slot))
            .flat_map(|slot| std::iter::repeat_n(slot, tokens(slot).min(TOKENS)))
            .collect();
        Ok(Some(Self {
            s,
            t,
            now,
            none,
            none_state,
            others,
            seen: RefCell::new(Vec::new()),
        }))
    }

    /// Whether the player may finish with the creatures declared.
    fn can_finish(&self) -> bool {
        self.paid(&[]).is_some_and(|paid| {
            (self.now.paying_for(self.now.unpaid, &paid)).can_finish(self.s, self.t, paid.goal)
        })
    }

    /// Whether some legal declaration adds `block` to those made.
    fn allows(&self, block: BlockPair<L::Slot>) -> bool {
        let mut taken = vec![false; self.others.len()];
        if let Some(at) = self.others.iter().position(|&other| other == block.0) {
            taken[at] = true;
        }
        self.allows_with(&mut taken, 0, block)
    }

    /// [`Paying::allows`] while the player pays for the creatures of `others` that `taken` marks,
    /// and any more of them from number `from` on.
    fn allows_with(&self, taken: &mut [bool], from: usize, block: BlockPair<L::Slot>) -> bool {
        let creatures: Vec<L::Slot> = (self.others.iter().zip(&*taken))
            .filter(|&(_, &taken)| taken)
            .map(|(&other, _)| other)
            .collect();
        // Another creature paid for never costs less.
        let Some(paid) = self.paid(&creatures) else {
            return false;
        };
        let board = self.now.paying_for(self.now.unpaid, &paid);
        let most = board.completions(self.s, self.t)(Some(block), Some(paid.goal));
        if most.is_some_and(|most| most >= paid.goal) {
            return true;
        }
        // More creatures help only where one alone may not block.
        if !board.has_alone_rule
            && board
                .tracked
                .iter()
                .all(|(_, attacker)| attacker.minimum <= 1)
        {
            return false;
        }
        for at in from..self.others.len() {
            let other = self.others[at];
            // Of creatures that nothing tells apart, the first are tried.
            let skipped = (0..at).any(|before| {
                let earlier = self.others[before];
                !taken[before] && (earlier == other || interchangeable(self.s, earlier, other))
            });
            if taken[at] || skipped {
                continue;
            }
            taken[at] = true;
            if self.allows_with(taken, at + 1, block) {
                return true;
            }
            taken[at] = false;
        }
        false
    }

    /// The set `creatures`, or `None` if the player can't pay for all of it.
    fn paid(&self, creatures: &[L::Slot]) -> Option<Paid<L>> {
        if let Some(seen) = (self.seen.borrow().iter()).find(|seen| seen.creatures == creatures) {
            return Some(seen.clone());
        }
        let most = block_cost::most_beside(self.s, self.t, self.now.player, creatures)?;
        let mut paid = Paid {
            creatures: creatures.to_vec(),
            most,
            goal: 0,
        };
        let s = self.none_state.as_ref().unwrap_or(self.s);
        let none = self.none.paying_for(self.now.unpaid, &paid);
        paid.goal = none.completions(s, self.t)(None, None).unwrap_or(0);
        self.seen.borrow_mut().push(paid.clone());
        Some(paid)
    }
}
