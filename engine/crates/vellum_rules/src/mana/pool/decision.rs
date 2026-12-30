//! What the payment checks of one priority decision share: the sources that every spell and ability
//! may draw on, and the most mana those make.
//!
//! Implements: none. Answers [`Funds`]' payability checks from what one decision found once.

use std::cell::{Cell, OnceCell};

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::UnsignedNumber;

use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::layout::{Layout, Small};
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::super::firsts::reads_first;
use super::super::remembered::Paying;
use super::super::rich::Reach;
use super::super::sources::Sources;
use super::super::{approximate, rich};
use super::{Funds, Outlets};

/// What the checks of one priority decision found of the player's sources, each part by the first
/// check that needs it. Every source counts, for a payment of nothing in particular
/// ([`Paying::NOTHING`]), so what a check of one spell or ability may use is never more.
pub(crate) struct DecisionSources<L: Layout = Small> {
    /// Allocated only when a check needs the rich path. `None` once found if there are more classes
    /// of sources than the layout holds.
    sources: OnceCell<Option<Box<Sources<L>>>>,
    /// What the checks so far found of the most mana the sources could make at once
    /// ([`rich::most_reachable`]).
    reach: Cell<Reach>,
}

impl<L: Layout> DecisionSources<L> {
    pub(crate) const fn new() -> Self {
        DecisionSources {
            sources: OnceCell::new(),
            reach: Cell::new(Reach::AtLeast(0)),
        }
    }

    /// The sources, or `None` if they don't fit in the layout.
    fn sources(&self, funds: &Funds<L>, s: &State<L>, t: &GameTable) -> Option<&Sources<L>> {
        self.sources
            .get_or_init(|| {
                Sources::of(s, t, funds.player, Bitboard::EMPTY, Paying::NOTHING)
                    .ok()
                    .map(Box::new)
            })
            .as_deref()
    }

    /// Whether `cost` needs more mana than every source at once could make.
    fn out_of_reach(
        &self,
        funds: &Funds<L>,
        s: &State<L>,
        t: &GameTable,
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
    ) -> bool {
        // Life may pay for a Phyrexian symbol.
        if cost.hybrid.phyrexian() > 0 {
            return false;
        }
        let need = cost.total(0);
        if matches!(self.reach.get(), Reach::AtLeast(least) if least < need) {
            let found = rich::most_reachable(funds, s, t, Paying::NOTHING, need);
            self.reach.set(found);
        }
        matches!(self.reach.get(), Reach::Most(most) if most < need)
    }
}

impl<L: Layout> Funds<L> {
    /// Checks rich sources for a spell after the plain check failed. When the game has no
    /// restricted mana, the same source classes apply for every spell in the decision.
    #[cold]
    #[inline(never)]
    pub(crate) fn pays_casting(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
        paying: Paying<L>,
        shared: &DecisionSources<L>,
    ) -> bool {
        if !self.may_have_rich {
            return false;
        }
        let none = Bitboard::EMPTY;
        if paying.is_limited() {
            return self.pays_for(s, t, cost, none, paying);
        }
        // A mana ability that exiles cards from a graveyard may not take the card being cast from
        // there, which is on the stack by the time mana is paid (see CR 601.2a).
        if t.can_either(Capability::RemembersMana, Capability::CardOutlet) {
            return self.pays_sharing(s, t, cost, none, paying, shared);
        }
        // The sources every spell shares may take life or energy that this one still costs.
        if !paying.owes_all().is_none() {
            let owing = Paying::NOTHING.owing_all(paying.owes_all());
            return self.pays_sharing(s, t, cost, none, owing, shared);
        }
        if !shared.out_of_reach(self, s, t, cost)
            // The payment's own scan widens if the sources don't fit in the layout.
            && shared.sources(self, s, t).is_none_or(|sources| {
                rich::pays_with_sources(s, t, self.player, cost, sources)
                    .unwrap_or_else(|_| approximate::assumed_payable())
            })
        {
            return true;
        }
        t.can(Capability::PricedMana)
            && rich::pays_through_outlets(s, t, self.player, cost, none, Paying::NOTHING)
                .unwrap_or_else(|_| approximate::assumed_payable())
    }

    /// [`Funds::pays_for`], for one check of a decision whose checks share `shared`. Most checks
    /// that fail the plain path are of costs that all the player's sources together can't pay, which
    /// the shared sources say without finding this payment's own.
    pub(crate) fn pays_sharing(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
        shared: &DecisionSources<L>,
    ) -> bool {
        // Restricted mana that only this payment may spend, and a mana ability whose price changes
        // once this payment has begun, are not in the shared sources.
        if !self.may_have_rich
            || paying.is_limited()
            || paying.reads_restrictions(t)
            || reads_first(t)
        {
            return self.pays_for(s, t, cost, exclude, paying);
        }
        if self.pays(s, t, cost, exclude) {
            return true;
        }
        if !self.beyond_every_source(s, t, cost, shared) {
            return rich::pays(self, s, t, cost, exclude, paying, Outlets::Count);
        }
        debug_assert!(
            Sources::of(s, t, self.player, exclude, paying).is_err()
                || Sources::of(s, t, self.player, exclude, paying).is_ok_and(|sources| {
                    rich::pays_with_sources(s, t, self.player, cost, &sources) != Ok(true)
                }),
            "a payment uses no source that the decision's shared sources lack"
        );
        t.can(Capability::PricedMana)
            && rich::pays_through_outlets(s, t, self.player, cost, exclude, paying)
                .unwrap_or_else(|_| approximate::assumed_payable())
    }

    /// Whether the rich path is known not to pay `cost` even with every source. It reads only the
    /// sources that a spell of the decision found: finding them for this costs as much as the
    /// payment's own scan, and few decisions check more than one ability so far.
    #[cold]
    #[inline(never)]
    fn beyond_every_source(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: ManaCost<impl UnsignedNumber, impl SymbolCount>,
        shared: &DecisionSources<L>,
    ) -> bool {
        shared.sources.get().is_some_and(|sources| {
            (sources.as_deref()).is_some_and(|sources| {
                rich::pays_with_sources(s, t, self.player, cost, sources) == Ok(false)
            })
        })
    }
}
