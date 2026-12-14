//! The announced damage shares of stack entries that needed a choice.
//!
//! Implements: none. Stores choices made under CR 601.2d.

use super::{StackEntry, TARGETS, TargetPlace};
use crate::fixed::Full;
use crate::layout::{Layout, Number, Queue, Small, TargetRow, UnsignedNumber};
use crate::relayout::Relayout;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// A share by target place. A zero denotes a share forced by the remaining total.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Shares<L: Layout = Small>(L::TargetRow<L::Count, TARGETS>);

impl<L: Layout> Default for Shares<L> {
    #[inline]
    fn default() -> Self {
        Self(L::TargetRow::empty())
    }
}

impl Copy for Shares<Small> {}

impl<L: Layout> Shares<L> {
    /// The chosen share, or zero when the amount was forced.
    #[inline]
    pub fn get(&self, place: TargetPlace) -> L::Count {
        self.0
            .as_slice()
            .get(place.index())
            .copied()
            .unwrap_or(L::Count::ZERO)
    }

    /// Records a positive share at `place`.
    pub fn record(&mut self, place: TargetPlace, amount: L::Count) {
        debug_assert!(!amount.is_zero(), "an announced share is positive");
        *self.0.at_mut(place.index()) = amount;
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.0.as_slice().iter().all(|&share| share.is_zero())
    }

    pub(crate) fn relayout<M: Layout>(&self) -> Shares<M> {
        let mut shares = Shares::default();
        for (i, &amount) in self.0.as_slice().iter().enumerate() {
            if !amount.is_zero() {
                let amount =
                    M::Count::try_from_u64(amount.to_u64()).expect("share fits in target layout");
                shares.record(TargetPlace::new(i), amount);
            }
        }
        shares
    }

    /// The shares recorded in this row, for fit checks.
    pub(crate) fn as_slice(&self) -> &[L::Count] {
        self.0.as_slice()
    }
}

pub(crate) const STACK_SHARES_ROWS: usize = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct StackShares<L: Layout> {
    pub(crate) position: usize,
    pub(crate) shares: Shares<L>,
}

impl Copy for StackShares<Small> {}

impl<L: Layout> Relayout for StackShares<L> {
    type In<M: Layout> = StackShares<M>;

    fn relayout<M: Layout>(&self) -> StackShares<M> {
        StackShares {
            position: self.position,
            shares: self.shares.relayout(),
        }
    }
}

impl<L: Layout> State<L> {
    /// The announced shares of the entry at `position`, counted from the bottom.
    pub fn stack_shares(&self, position: usize) -> Shares<L> {
        self.stack_damage
            .iter()
            .find(|row| row.position == position)
            .map_or_else(Shares::default, |row| row.shares.clone())
    }

    /// Records one announced share of the top entry (see CR 601.2d).
    pub fn announce_share(&mut self, place: TargetPlace, amount: L::Count) -> Result<(), Full> {
        let position = self.stack.len() - 1;
        debug_assert!(place.index() < self.stack.as_slice()[position].targets.len());
        if let Some(row) = self.stack_damage.as_mut_slice().last_mut()
            && row.position == position
        {
            row.shares.record(place, amount);
            return Ok(());
        }
        let mut shares = Shares::default();
        shares.record(place, amount);
        self.keep_stack_shares(shares)
    }

    /// Records the original's shares for a copy just put on the stack (see CR 707.10).
    pub fn keep_stack_shares(&mut self, shares: Shares<L>) -> Result<(), Full> {
        if !shares.is_empty() {
            let position = self.stack.len() - 1;
            debug_assert!(
                self.stack_damage
                    .as_slice()
                    .last()
                    .is_none_or(|row| row.position < position)
            );
            self.stack_damage.push(StackShares { position, shares })?;
        }
        Ok(())
    }

    /// Takes the top entry and its announced shares for resolution (see CR 601.2d).
    /// The caller has already checked that there is an entry to resolve.
    #[inline]
    pub fn pop_resolving_entry(&mut self, t: &GameTable) -> (StackEntry<L>, Shares<L>) {
        let entry = self.stack.pop().expect("a stack entry to resolve");
        let shares = if t.can(Capability::DividesDamage) {
            self.take_top_shares()
        } else {
            Shares::default()
        };
        if !self.stack.is_empty() {
            self.forget_top_targets();
        }
        (entry, shares)
    }

    /// After popping the top entry, takes its row if it had one.
    #[cold]
    #[inline(never)]
    pub(super) fn take_top_shares(&mut self) -> Shares<L> {
        if self
            .stack_damage
            .as_slice()
            .last()
            .is_some_and(|row| row.position == self.stack.len())
        {
            self.stack_damage
                .pop()
                .expect("the top entry's shares")
                .shares
        } else {
            Shares::default()
        }
    }

    /// Removes the row at `position` and moves those above it down with their entries.
    pub(super) fn remove_stack_shares(&mut self, position: usize) -> Shares<L> {
        let first = self
            .stack_damage
            .as_slice()
            .partition_point(|row| row.position < position);
        let shares = if self
            .stack_damage
            .as_slice()
            .get(first)
            .is_some_and(|row| row.position == position)
        {
            self.stack_damage.remove(first).shares
        } else {
            Shares::default()
        };
        for row in &mut self.stack_damage.as_mut_slice()[first..] {
            row.position -= 1;
        }
        shares
    }
}
