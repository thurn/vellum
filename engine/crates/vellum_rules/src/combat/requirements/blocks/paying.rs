//! The declaration of blockers while some of the defending player's creatures can't block unless
//! that player pays mana for each of them ([`crate::combat::own_cost`]).
//!
//! No requirement makes the player pay (see [CR 509.1c]): "If a creature can't block unless a
//! player pays a cost, that player is not required to pay that cost, even if blocking with that
//! creature would increase the number of requirements being obeyed." So what counts is which of
//! those creatures the player pays for, the *payers* here. A declaration is legal if they can be
//! paid for, and if it obeys as many requirements as any that uses no other payer.
//!
//! A pick is offered if some set of payers, those declared already among them, has a legal
//! declaration with it. An attacker with menace may be blocked by two creatures that are both
//! paid for, so the sets with more payers than the pick needs are tried too.
//!
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Blocker search helper for `combat::requirements`.

use std::cell::RefCell;

use super::{BlockBoard, BlockPair};
use crate::bitboard::Bitboard;
use crate::card::Types;
use crate::combat::{block_cost, defenders, own_cost, withdraw_blocks};
use crate::continuous::layers;
use crate::engine::{collapse, interchangeable};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// The declaration of a player with a creature that costs mana to block with.
pub(in crate::combat::requirements) struct Paying<'a, L: Layout> {
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    /// The declaration so far, and the same with no blocker declared.
    now: BlockBoard<L>,
    none: BlockBoard<L>,
    none_state: Option<State<L>>,
    /// The creatures declared that are paid for, and the others that would have to be, each token
    /// of a stack listed by itself.
    declared: Vec<L::Slot>,
    others: Vec<L::Slot>,
    /// The sets of payers looked at, each with the most creatures that can block and the most
    /// requirements such a declaration obeys.
    seen: RefCell<Vec<Payers<L>>>,
}

/// One set of payers.
#[derive(Clone)]
struct Payers<L: Layout> {
    creatures: Vec<L::Slot>,
    limit: u16,
    goal: u32,
}

impl<'a, L: Layout> Paying<'a, L> {
    /// The declaration of `player`, if some creature of theirs costs mana to block with. One test
    /// in a game with no card that says so.
    #[inline]
    pub(in crate::combat::requirements) fn of(
        s: &'a State<L>,
        t: &'a GameTable,
        player: Seat,
    ) -> Result<Option<Self>, Full> {
        if own_cost::possible(t) {
            Self::in_force(s, t, player)
        } else {
            Ok(None)
        }
    }

    #[cold]
    #[inline(never)]
    fn in_force(s: &'a State<L>, t: &'a GameTable, player: Seat) -> Result<Option<Self>, Full> {
        let (mut declared, mut others) = (Bitboard::EMPTY, Bitboard::EMPTY);
        for (slot, derived) in s.permanents_with_derived() {
            if derived.controller != player
                || !derived.types.contains(Types::CREATURE)
                || !own_cost::owes(s, t, slot)
            {
                continue;
            }
            if s.object(slot).is_blocking() {
                declared.insert(slot);
            } else {
                others.insert(slot);
            }
        }
        if declared.is_empty() && others.is_empty() {
            return Ok(None);
        }
        let now = BlockBoard::of(s, t, player);
        let none_state = if now.declared.is_empty() {
            None
        } else {
            let mut none = s.clone();
            withdraw_blocks(&mut none, player);
            layers::refresh(&mut none, t, &mut Sink::default())?;
            Some(none)
        };
        let none = BlockBoard::of(none_state.as_ref().unwrap_or(s), t, player);
        Ok(Some(Self {
            s,
            t,
            player,
            now,
            none,
            none_state,
            declared: own_cost::each(s, declared),
            others: own_cost::each(s, others),
            seen: RefCell::new(Vec::new()),
        }))
    }

    /// The done option and the candidates of `able` that lead to a legal declaration.
    pub(in crate::combat::requirements) fn options(
        &self,
        able: Bitboard<L::Slot>,
    ) -> (bool, Bitboard<L::Slot>) {
        let kept = able.filter(|blocker| {
            let targets = collapse(self.s, self.now.legal_targets(self.s, self.t, blocker));
            targets.any(|attacker| self.allows((blocker, attacker)))
        });
        (self.can_finish(), kept)
    }

    /// The attackers `blocker` can block that lead to a legal declaration.
    pub(in crate::combat::requirements) fn targets(&self, blocker: L::Slot) -> Bitboard<L::Slot> {
        let targets = collapse(self.s, self.now.legal_targets(self.s, self.t, blocker));
        targets.filter(|attacker| self.allows((blocker, attacker)))
    }

    /// Whether the player may finish with the creatures declared.
    fn can_finish(&self) -> bool {
        self.payers(&self.declared).is_some_and(|payers| {
            self.with(&self.now, &payers)
                .can_finish(self.s, self.t, payers.goal)
        })
    }

    /// Whether some legal declaration adds `block` to those made.
    fn allows(&self, block: BlockPair<L::Slot>) -> bool {
        let mut taken = vec![false; self.others.len()];
        if let Some(at) = self.others.iter().position(|&other| other == block.0) {
            // A player who refused to pay for blocks another player chose isn't asked again.
            if defenders::most(self.s) != u8::MAX {
                return false;
            }
            taken[at] = true;
        }
        self.allows_with(&mut taken, 0, block)
    }

    /// [`Paying::allows`] with the creatures of `others` that `taken` marks as payers, and any
    /// more of them from number `from` on.
    fn allows_with(&self, taken: &mut Vec<bool>, from: usize, block: BlockPair<L::Slot>) -> bool {
        let mut creatures = self.declared.clone();
        creatures.extend(
            (self.others.iter().zip(&*taken))
                .filter(|&(_, &taken)| taken)
                .map(|(&other, _)| other),
        );
        // Another payer never costs less.
        let Some(payers) = self.payers(&creatures) else {
            return false;
        };
        let board = self.with(&self.now, &payers);
        let most = board.completions(self.s, self.t)(Some(block), Some(payers.goal));
        if most.is_some_and(|most| most >= payers.goal) {
            return true;
        }
        // More creatures help only where one alone may not block.
        let needs_company = board.has_alone_rule
            || board
                .tracked
                .iter()
                .any(|(_, attacker)| attacker.minimum > 1);
        if !needs_company || defenders::most(self.s) != u8::MAX {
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

    /// The set of payers `creatures`, or `None` if they can't all be paid for.
    fn payers(&self, creatures: &[L::Slot]) -> Option<Payers<L>> {
        if !creatures.is_empty() && block_cost::most(self.s, self.t, self.player, creatures) == 0 {
            return None;
        }
        let seen = (self.seen.borrow().iter())
            .find(|seen| seen.creatures == creatures)
            .cloned();
        Some(seen.unwrap_or_else(|| {
            let limit = super::super::block_limit(self.s, self.t, self.player, creatures);
            let mut payers = Payers {
                creatures: creatures.to_vec(),
                limit: u16::from(limit),
                goal: 0,
            };
            let s = self.none_state.as_ref().unwrap_or(self.s);
            let none = self.with(&self.none, &payers);
            payers.goal = none.completions(s, self.t)(None, None).unwrap_or(0);
            self.seen.borrow_mut().push(payers.clone());
            payers
        }))
    }

    /// `board` where only the creatures of `payers` are paid for.
    fn with(&self, board: &BlockBoard<L>, payers: &Payers<L>) -> BlockBoard<L> {
        let barred = (self.others.iter().copied())
            .filter(|slot| !payers.creatures.contains(slot))
            .collect();
        BlockBoard {
            attackers: board.attackers,
            tracked: board.tracked.clone(),
            pairs: board.pairs.clone(),
            groups: board.groups.clone(),
            any: board.any.clone(),
            plain: board.plain,
            declared: board.declared,
            limit: payers.limit,
            has_alone_rule: board.has_alone_rule,
            barred,
            payers: payers.creatures.clone(),
        }
    }
}
