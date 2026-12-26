//! The sources whose mana a spell counts by what made it, as "for each mana from a Cave spent to
//! cast it" does, and how much of that mana a plan spends. Of the plans that are alike in what
//! they leave the player, a payment for such a spell takes the one that spends the most.
//!
//! Implements: none. Ranks the payments of the mana planner.

use std::cell::Cell;

use vellum_card::mana::SymbolCount;
use vellum_kernel::UnsignedNumber;

use super::super::remembered::Paying;
use super::super::rich::{all_spent, marked_spent, watched_extras};
use super::super::snow::{Mana, Needs};
use super::super::solver::{Plan, PlanRef, RememberedSet};
use super::super::{CLASSES, KINDS};
use super::{CLASS_ALTERNATIVE, COSTLY_RANK, Class, Sources};
use crate::bitboard::Bitboard;
use crate::card::ManaCost;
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
    /// Whether the spell gains by more of it, as one that counts the snow mana spent on it does even
    /// where that mana also pays its {S}.
    gains: bool,
    /// How many {S} symbols the cost being paid has, which the search sets for each cost it tries
    /// ([`Sources::need_snow`]): a scan does not depend on the cost.
    needed: Cell<u64>,
    /// The symbols of that cost, where how much snow mana a plan spends does not say alone that it
    /// pays them ([`Needs::need_matching`]).
    needs: Cell<Option<Needs>>,
    /// The kinds of mana that count, a bit each ([`Paying::kinds_counted`]).
    kinds: u8,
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
        let kinds = paying.kinds_counted();
        let of_kind = |kind: usize| kinds & (1 << kind) != 0;
        let mut pool = [0; KINDS];
        for m in s.player(player).marked_mana() {
            if counted(m.marks) && of_kind(m.color.index()) {
                pool[m.color.index()] += u64::from(m.chosen_type);
            }
        }
        let entries = s.player(player).remembered_mana();
        let remembered = (self.remembered().iter().enumerate())
            .filter(|&(_, &(at, kind, _))| {
                counted(entries[usize::from(at)].marks) && of_kind(kind.into())
            })
            .fold(0, |bits, (i, _)| bits | 1 << i);
        self.watched = Some(Box::new(Watched {
            classes: (self.classes.iter())
                .map(|c| !c.is_hand() && c.members & watched == c.members && c.kinds & kinds != 0)
                .collect(),
            extras: watched_extras(&self.extras, watched),
            pool,
            remembered,
            for_snow: paying.asks_snow(),
            gains: !paying.asks_snow() || paying.counts_snow(),
            needed: Cell::new(0),
            needs: Cell::new(None),
            kinds,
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
            Some(watched) if watched.gains => self.counted_of(watched, plan, total),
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

    /// Notes the symbols of the cost to be paid next, `cost`, whose colored ones mana of snow sources
    /// pays too if `any_color`.
    #[inline]
    pub(in crate::mana) fn need_snow(
        &self,
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
        any_color: bool,
    ) {
        if let Some(watched) = &self.watched {
            let needs = Needs::of(cost, any_color);
            watched.needed.set(needs.snow());
            (watched.needs).set(needs.need_matching().then_some(needs));
        }
    }

    /// Whether which mana pays which symbols of the cost being paid has to be matched
    /// ([`Sources::needs`]).
    #[inline]
    pub(in crate::mana) fn asks_matching(&self) -> bool {
        (self.watched.as_ref())
            .is_some_and(|watched| watched.for_snow && watched.needs.get().is_some())
    }

    /// How many {S} symbols the cost being paid has.
    #[cold]
    pub(in crate::mana) fn snow_needed(&self) -> u64 {
        (self.watched.as_ref()).map_or(0, |watched| watched.needed.get())
    }

    /// The symbols of the cost being paid, where which mana pays which of them has to be matched
    /// ([`Sources::need_snow`]).
    #[cold]
    #[inline(never)]
    pub(in crate::mana) fn needs(&self) -> Option<Needs> {
        self.watched
            .as_ref()
            .and_then(|watched| watched.needs.get())
    }

    /// Whether the mana `plan` spends pays the symbols that depend on what made it, where each class
    /// of sources spends as much as `spent` says.
    #[inline]
    pub(in crate::mana) fn spread_pays(
        &self,
        plan: &Plan<L>,
        spent: &L::Table<u32, CLASSES>,
    ) -> bool {
        match &self.watched {
            Some(watched) if watched.for_snow => (watched.needs.get()).is_none_or(|needs| {
                needs.paid_by(&self.mana_of(watched, PlanRef::plain(plan), Some(spent)))
            }),
            _ => true,
        }
    }

    /// Whether `plan` spends on a cost of `total` mana enough mana of snow sources for its {S}
    /// symbols, or for each symbol that asks what made its mana ([`Sources::need_snow`]).
    #[inline]
    pub(in crate::mana) fn pays_snow(&self, plan: PlanRef<'_, L>, total: u64) -> bool {
        match &self.watched {
            Some(watched) if watched.for_snow => {
                self.counted_of(watched, plan, total) >= watched.needed.get()
                    && (watched.needs.get())
                        .is_none_or(|needs| needs.paid_by(&self.mana_of(watched, plan, None)))
            }
            _ => true,
        }
    }

    /// Whether the spell gains by more of the mana that is counted ([`Watched::gains`]).
    #[inline]
    pub(in crate::mana) fn gains(&self) -> bool {
        self.watched.as_ref().is_some_and(|watched| watched.gains)
    }

    /// Whether the mana that a plan spends is counted to pay {S} ([`Watched::for_snow`]).
    #[inline]
    pub(in crate::mana) fn counts_for_snow(&self) -> bool {
        self.watched
            .as_ref()
            .is_some_and(|watched| watched.for_snow)
    }

    /// Every permanent and card among these sources.
    pub(in crate::mana) fn all_members(&self) -> Bitboard<L::Slot> {
        (self.classes().iter().map(|c| c.members))
            .chain(self.extras.iter().map(|extra| extra.members))
            .fold(Bitboard::EMPTY, |all, members| all | members)
    }

    /// The mana that these sources and `player`'s pool could make for the payment at once, but for
    /// what a source makes in sequence and the larger amount of one that makes two.
    #[cold]
    pub(in crate::mana) fn all_mana(&self, s: &State<L>, player: Seat) -> Vec<Mana> {
        let mut plan = Plan::<L> {
            spend: self.pool(s, player),
            remembered: self.all_remembered(),
            ..Plan::default()
        };
        for (i, c) in self.classes().iter().enumerate() {
            plan.taps[i] = if c.is_twin() { 0 } else { c.count() };
        }
        (self.watched.as_ref()).map_or_else(Vec::new, |watched| {
            self.mana_of(watched, PlanRef::plain(&plan), None)
        })
    }

    /// The mana that `plan` spends: what each source it taps makes, or as much of that as `spent` says
    /// for each class.
    #[cold]
    #[inline(never)]
    fn mana_of(
        &self,
        watched: &Watched,
        plan: PlanRef<'_, L>,
        spent: Option<&L::Table<u32, CLASSES>>,
    ) -> Vec<Mana> {
        let mut mana = Vec::new();
        for (i, &(_, kind, _)) in self.remembered().iter().enumerate() {
            if plan.remembered & (1 << i) != 0 {
                let snow = watched.remembered & (1 << i) != 0;
                mana.push(Mana::spent(1 << kind, snow, 1));
            }
        }
        // Snow mana pays all that other mana of its kind does.
        let mut of_kind = |kind: usize, n: u64, snow: u64| {
            let snow = snow.min(n);
            mana.push(Mana::spent(1 << kind, true, snow));
            mana.push(Mana::spent(1 << kind, false, n - snow));
        };
        if let Some(seq) = plan.sequence {
            let (classes, extras) = (&watched.classes, &watched.extras);
            let marked = marked_spent(self, plan, seq, watched.pool, classes, extras);
            for (kind, n) in all_spent(self, seq).into_iter().enumerate() {
                of_kind(kind, n, marked[kind]);
            }
            return mana;
        }
        for (kind, n) in plan.spend.iter().enumerate() {
            of_kind(kind, n.to_u64(), watched.pool[kind]);
        }
        let taps = self.classes().iter().zip(plan.taps.iter());
        for (i, ((c, &n), &snow)) in taps.zip(&watched.classes).enumerate() {
            let taps = u64::from(n);
            let (most, least) = match spent {
                Some(spent) => (spent[i].into(), spent[i].into()),
                None => (taps * u64::from(c.amount), taps),
            };
            mana.push(Mana {
                kinds: c.kinds,
                snow,
                most,
                least,
            });
        }
        mana
    }

    #[cold]
    #[inline(never)]
    fn counted_of(&self, watched: &Watched, plan: PlanRef<'_, L>, total: u64) -> u64 {
        let entries = u64::from((plan.remembered & watched.remembered).count_ones());
        let counted = if let Some(seq) = plan.sequence {
            let (classes, extras) = (&watched.classes, &watched.extras);
            (marked_spent(self, plan, seq, watched.pool, classes, extras).iter())
                .enumerate()
                .filter(|&(kind, _)| watched.kinds & (1 << kind) != 0)
                .fold(0, |sum: u64, (_, &n)| sum.saturating_add(n))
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
