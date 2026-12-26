//! The sources whose mana a spell counts by what made it, as "for each mana from a Cave spent to
//! cast it" does, and how much of that mana a plan spends. Of the plans that are alike in what
//! they leave the player, a payment for such a spell takes the one that spends the most.
//!
//! Implements: none. Ranks the payments of the mana planner.

use std::cell::Cell;

use vellum_kernel::UnsignedNumber as _;

use super::super::KINDS;
use super::super::remembered::Paying;
use super::super::rich::{marked_spent, watched_extras};
use super::super::solver::{PlanRef, RememberedSet};
use super::{CLASS_ALTERNATIVE, COSTLY_RANK, Class, Sources};
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _, Table as _};
use crate::state::State;

/// The mana that a spell counts, among what may pay for it.
#[derive(Clone, Debug)]
pub(in crate::mana) struct Watched {
    /// Whether each of [`Sources::classes`] makes it.
    classes: Vec<bool>,
    /// Whether each of [`Sources::extras`] makes it.
    extras: Vec<bool>,
    /// How much of the floating mana of each kind is marked as such.
    pool: [u64; KINDS],
    /// The entries of [`Sources::remembered`] marked as such, a bit each.
    remembered: RememberedSet,
    /// Whether it is counted because it alone pays {S}, and not because the spell counts it: then
    /// the player gains nothing by spending more of it than the {S} symbols take.
    for_snow: bool,
    /// How many {S} symbols the cost being paid has, which the search sets for each cost it tries
    /// ([`Sources::need_snow`]): a scan does not depend on the cost.
    needed: Cell<u64>,
}

/// Ranks the classes of `classes` whose sources are in `watched` before every other, so that a
/// search for plans taps them first. Those that a payment sacrifices or that cost more than a
/// tap keep their rank, and so does a source's larger amount, which must follow its smaller one.
#[cold]
#[inline(never)]
pub(super) fn rank_first<L: Layout>(classes: &mut [Class<L>], watched: Bitboard<L::Slot>) {
    for c in classes {
        if c.rank < COSTLY_RANK
            && c.flags & CLASS_ALTERNATIVE == 0
            && c.members & watched == c.members
        {
            c.rank = 0;
        }
    }
}

impl<L: Layout> Sources<L> {
    /// Notes which of these sources are in `watched`, once their order is settled, and which of
    /// `player`'s floating mana `paying` counts.
    #[cold]
    #[inline(never)]
    pub(super) fn watch(
        &mut self,
        s: &State<L>,
        player: Seat,
        watched: Bitboard<L::Slot>,
        paying: Paying<L>,
    ) {
        let counted = |marks: u8| marks & paying.marks() != 0;
        let mut pool = [0; KINDS];
        for m in s.player(player).marked_mana() {
            if counted(m.marks) {
                pool[m.color.index()] += u64::from(m.chosen_type);
            }
        }
        let entries = s.player(player).remembered_mana();
        let remembered = (self.remembered().iter().enumerate())
            .filter(|&(_, &(at, ..))| counted(entries[usize::from(at)].marks))
            .fold(0, |bits, (i, _)| bits | 1 << i);
        self.watched = Some(Box::new(Watched {
            classes: (self.classes.iter())
                .map(|c| !c.is_hand() && c.members & watched == c.members)
                .collect(),
            extras: watched_extras(&self.extras, watched),
            pool,
            remembered,
            for_snow: paying.asks_snow(),
            needed: Cell::new(0),
        }));
    }

    /// How much of the mana that `plan` spends on a cost of `total` mana the spell paid for
    /// counts: 0 for a payment that counts none.
    #[inline]
    pub(in crate::mana) fn counted(&self, plan: PlanRef<'_, L>, total: u64) -> u64 {
        self.watched
            .as_ref()
            .map_or(0, |watched| self.counted_of(watched, plan, total))
    }

    /// How much of the mana that `plan` spends the spell gains by, so that a plan that spends more is
    /// better: [`Sources::counted`], but 0 where the mana is counted only to pay {S}.
    #[inline]
    pub(in crate::mana) fn gained(&self, plan: PlanRef<'_, L>, total: u64) -> u64 {
        match &self.watched {
            Some(watched) if !watched.for_snow => self.counted_of(watched, plan, total),
            _ => 0,
        }
    }

    /// The most mana that a payment could spend and count, or more: `u64::MAX` where a source makes its
    /// mana in sequence.
    #[cold]
    pub(in crate::mana) fn most_counted(&self) -> u64 {
        let Some(watched) = &self.watched else {
            return 0;
        };
        if watched.extras.contains(&true) {
            return u64::MAX;
        }
        let made = (self.classes().iter().zip(&watched.classes))
            .filter(|&(_, &counted)| counted)
            .map(|(c, _)| u64::from(c.count()) * u64::from(c.amount));
        (made.chain(watched.pool)).fold(watched.remembered.count_ones().into(), u64::saturating_add)
    }

    /// Notes that the cost to be paid next has `snow` {S} symbols.
    #[inline]
    pub(in crate::mana) fn need_snow(&self, snow: u64) {
        if let Some(watched) = &self.watched {
            watched.needed.set(snow);
        }
    }

    /// Whether `plan` spends on a cost of `total` mana enough mana of snow sources for its {S}
    /// symbols ([`Sources::need_snow`]).
    #[inline]
    pub(in crate::mana) fn pays_snow(&self, plan: PlanRef<'_, L>, total: u64) -> bool {
        match &self.watched {
            Some(watched) if watched.for_snow => {
                self.counted_of(watched, plan, total) >= watched.needed.get()
            }
            _ => true,
        }
    }

    /// Whether the mana that a plan spends is counted only to pay {S} ([`Watched::for_snow`]).
    #[inline]
    pub(in crate::mana) fn counts_for_snow(&self) -> bool {
        self.watched
            .as_ref()
            .is_some_and(|watched| watched.for_snow)
    }

    #[cold]
    #[inline(never)]
    fn counted_of(&self, watched: &Watched, plan: PlanRef<'_, L>, total: u64) -> u64 {
        let entries = u64::from((plan.remembered & watched.remembered).count_ones());
        let counted = if let Some(seq) = plan.sequence {
            marked_spent(
                self,
                plan,
                seq,
                watched.pool,
                &watched.classes,
                &watched.extras,
            )
        } else {
            let floating = (plan.spend.iter().zip(watched.pool))
                .map(|(n, marked)| n.to_u64().min(marked))
                .sum::<u64>();
            // What the taps make and what of it the cost needn't spend, by whether it counts.
            let mut makes = [0u64; 2];
            let mut spare = [0u64; 2];
            let taps = self.classes().iter().zip(plan.taps.iter());
            for ((c, &n), &watched) in taps.zip(&watched.classes) {
                let (n, amount) = (u64::from(n), u64::from(c.amount));
                makes[usize::from(watched)] += n * amount;
                spare[usize::from(watched)] += n * amount.saturating_sub(1);
            }
            // The classes that count come first, so the mana left over is another's if it can
            // be ([`super::super::solver::spent_by_class`]).
            let paid = (plan.spend.iter()).fold(0, |sum: u64, n| sum.saturating_add(n.to_u64()));
            let over = (paid.saturating_add(makes[0] + makes[1]))
                .saturating_add(plan.remembered.count_ones().into())
                .saturating_sub(total);
            let left = over.saturating_sub(spare[0]).min(spare[1]);
            floating.saturating_add(makes[1] - left)
        };
        counted.saturating_add(entries).min(total)
    }
}
