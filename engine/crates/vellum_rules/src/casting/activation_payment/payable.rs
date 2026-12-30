//! Whether the mana cost of an activation can be paid with what its player has, and paying it one
//! unit of mana at a time.
//!
//! Implements: none. The payments that the rules declared by the parent module name.

use super::{ActivationPayment, UnitPaid};
use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost};
use crate::casting::outlets::{self, simulate};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::mana::{self, Funds};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};
use vellum_kernel::layout::PaymentCost;

impl<L: Layout> ActivationPayment<L> {
    #[cold]
    #[inline(never)]
    pub(in crate::casting) fn payable(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: PaymentCost<L>,
    ) -> Result<bool, Full> {
        self.payable_within(s, t, cost, outlets::most_activations::<L>(cost))
    }

    /// [`Self::payable`] with at most `activations` outlet activations before the payment.
    fn payable_within(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: PaymentCost<L>,
        activations: u64,
    ) -> Result<bool, Full> {
        // The mana abilities may tap the permanents the cost untaps, so they are asked for only
        // after the mana.
        if !self.untaps() && !self.other_costs_available(s, t) {
            return Ok(false);
        }
        let mut matched = cost;
        if !self
            .plans(s, t, &mut Sink::off(), &mut matched, true)?
            .is_empty()
        {
            return Ok(true);
        }
        if activations == 0 || !t.can(Capability::PricedMana) {
            return Ok(false);
        }
        let keeps = |after: &State<L>, cost| self.payable_within(after, t, cost, activations - 1);
        outlets::payable_through(
            s,
            t,
            self.player,
            cost,
            self.exclude,
            self.paying(s, t),
            &keeps,
        )
    }

    /// Reuses the decision's funds for a payment in the printed colors. Reserve the
    /// activation's source if a later part needs it. That payment still works if making
    /// its mana ends the permission to use other colors.
    ///
    /// With no rich sources or source with an alternative sacrifice ability, the funds
    /// also rule out a cost they cannot cover, even with the spending permission applied.
    ///
    /// Where the payment does not fit the layout, the answer is assumed
    /// ([`mana::assumed_payable`]), so that the game widens before it offers the ability.
    #[cold]
    #[inline(never)]
    pub(in crate::casting) fn payable_with_funds(
        &self,
        s: &State<L>,
        t: &GameTable,
        funds: &Funds<L>,
        cost: PaymentCost<L>,
    ) -> bool {
        if self.removal.is_some()
            || self.graveyard.is_some()
            || self.hand.is_some()
            || self.added.is_some()
        {
            return self
                .payable(s, t, cost)
                .unwrap_or_else(|_| mana::assumed_payable());
        }
        let mut reserve = self.exclude;
        if self.needs_source {
            reserve.insert(self.source.slot);
        }
        // Mana whose restriction pays for everything but other spells pays for this ability
        // too; in a game whose cards make no such mana, `NOTHING` reads no restriction.
        let paying = self.paying(s, t);
        // The funds don't say which of their mana a snow source makes.
        let counted = !paying.is_limited();
        if counted
            && !self.spends(s, t).limits()
            && (funds.pays(s, t, cost, reserve)
                || (paying.reads_restrictions(t)
                    && funds.pays_restricted(s, t, cost, reserve, paying)))
        {
            return true;
        }
        if counted
            && !t.can_either(Capability::PricedMana, Capability::ManaChanges)
            && !t.can(Capability::SacrificeAlternative)
            && let Ok((spends, matched)) = self.matching_cost(s, t, cost)
            && ((!self.needs_source && spends.ways(matched).all(|way| way == cost))
                || !(spends.ways(matched)).any(|way| funds.pays(s, t, way, self.exclude)))
        {
            return false;
        }
        self.payable(s, t, cost)
            .unwrap_or_else(|_| mana::assumed_payable())
    }

    /// Ask for mana abilities until a whole payment is possible from the pool. Choosing
    /// a pool unit commits to spending that mana before taking any further actions.
    #[cold]
    #[inline(never)]
    pub(in crate::casting) fn manual_options(
        &self,
        s: &State<L>,
        t: &GameTable,
        printed: PaymentCost<L>,
        remaining: PaymentCost<L>,
    ) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
        let funding = remaining == printed;
        let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
        // Spending from the pool ends the mana abilities, one of which may still have to tap a
        // permanent that the cost untaps.
        let spends = !self.untaps() || self.other_costs_available(s, t);
        for color in ManaColor::ALL.into_iter().filter(|_| spends) {
            if self.pool_unit(s, t, remaining, color)?.is_some() {
                out.push(Opt::Pool(color))?;
            }
        }
        if funding {
            self.funding_options(s, t, printed, &mut out)?;
        }
        Ok(out)
    }

    fn funding_options(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: PaymentCost<L>,
        out: &mut L::Queue<Opt<L>, OPTIONS>,
    ) -> Result<(), Full> {
        let fodder = if t.can(Capability::PricedMana) {
            let paying = self.paying(s, t);
            outlets::sacrificed(&mana::outlets_for(s, t, self.player, self.exclude, paying))
        } else {
            Bitboard::EMPTY
        };
        let candidates =
            mana::manual_candidates(s, t, self.player, ManaCost::NONE, self.paying(s, t), fodder)?;
        for &option in candidates.iter() {
            if matches!(option, mana::ManualOption::Pool(_))
                || (option.slot()).is_some_and(|slot| self.exclude.contains(slot))
            {
                continue;
            }
            let after = simulate(s, t, |after, sink| {
                mana::manual_float(after, t, sink, self.player, option)
            })?;
            if self.payable(&after, t, cost)? {
                out.push(option.into())?;
            }
        }
        if t.can(Capability::PricedMana) {
            let keeps = |after: &State<L>, cost| self.payable(after, t, cost);
            let paying = self.paying(s, t);
            let all = mana::outlets_for(s, t, self.player, self.exclude, paying);
            for ways in outlets::by_ability(&all) {
                if outlets::takes_any(s, t, ways, cost, &keeps)? {
                    out.push(outlets::activation(ways))?;
                }
            }
        }
        Ok(())
    }

    /// What one floating mana of `color` pays of `remaining`, as a cost of that one mana, and what
    /// is then left: the first part it may pay that leaves a rest which the other floating mana
    /// pays. `None` where there is none.
    ///
    /// Both keep their printed symbols, and what mana pays them is read again for each mana spent,
    /// so that the rest can be paid in every way that is still allowed. Only mana already in the pool
    /// is spent from then on ([`Self::manual_options`]), so nothing the payer does in between can end
    /// the permission.
    pub(in crate::casting) fn pool_unit(
        &self,
        s: &State<L>,
        t: &GameTable,
        remaining: PaymentCost<L>,
        color: ManaColor,
    ) -> Result<Option<UnitPaid<L>>, Full> {
        let kind = color.index();
        let floating = mana::Floating::of(s, self.player, &self.paying(s, t));
        let spends = self.spends(s, t);
        for (unit, rest) in spends.paying_one(remaining, kind) {
            let Some(after) = floating.spending(kind, unit.snow() > 0) else {
                continue;
            };
            let matched = Self::matched(spends, rest)?;
            if spends.ways(matched).any(|way| after.pays(way)) {
                return Ok(Some((unit, rest)));
            }
        }
        Ok(None)
    }
}
