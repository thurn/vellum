//! Whether the mana cost of an activation can be paid with what its player has, and paying it one
//! unit of mana at a time.
//!
//! Implements: none. The payments that the rules declared by the parent module name.

use super::{ActivationPayment, ChosenRemoval, UnitPaid};
use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost};
use crate::casting::outlets::{self, simulate};
use crate::casting::parts;
use crate::casting::steps::top;
use crate::decision::{OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::mana::{self, Funds, ManualOption};
use crate::replacement::event::Sink;
use crate::state::{Casting, State};
use crate::table::{Capability, GameTable};
use vellum_card::{Chosen, CostAction, Words};
use vellum_kernel::layout::PaymentCost;

/// A mana ability activated, and the state after it.
type Floated<L> = (ManualOption<L>, State<L>);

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
        if self.untaps() && self.untap_float(s, t, cost)?.is_some() {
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
            || self.random_discard.is_some()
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

    /// The mana ability to activate first so that a cost that untaps permanents can be paid
    /// with `cost`, where no plan pays it as things are (see [CR 601.2g]: "the player then has a
    /// chance to activate mana abilities"). It taps one of the permanents the cost untaps for mana
    /// the cost may not need, which stays in the pool. `None` if no run of such abilities leaves
    /// a plan that pays; if the untap part is payable already, as tapping more can't help then; or
    /// if there is no mana to pay, as then no mana ability may be activated.
    ///
    /// The run takes the first ability that taps one more of those permanents and keeps the mana
    /// payable, and never goes back: mana floated stays in the pool, so tapping one permanent
    /// takes no way to pay from the others. Trying every order instead would not finish for a
    /// cost that untaps fifteen.
    ///
    /// [CR 601.2g]: https://yawgatog.com/resources/magic-rules/#R6012g
    #[cold]
    #[inline(never)]
    fn untap_float(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: PaymentCost<L>,
    ) -> Result<Option<ManualOption<L>>, Full> {
        let Some((ChosenRemoval::Untap(chosen, _), words)) = self.removal else {
            return Ok(None);
        };
        if cost.is_zero() || self.other_costs_available(s, t) {
            return Ok(None);
        }
        let mut first = None;
        let mut floated: Option<State<L>> = None;
        loop {
            let now = floated.as_ref().unwrap_or(s);
            let Some((option, after)) = self.float_step(now, t, cost, (chosen, words))? else {
                return Ok(None);
            };
            let first = *first.get_or_insert(option);
            if self.other_costs_available(&after, t) {
                let mut matched = cost;
                let plans = self.plans(&after, t, &mut Sink::off(), &mut matched, true)?;
                return Ok((!plans.is_empty()).then_some(first));
            }
            floated = Some(after);
        }
    }

    /// The next ability of [`Self::untap_float`]'s run, and the state after it.
    fn float_step(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: PaymentCost<L>,
        (chosen, words): (&Chosen, Words),
    ) -> Result<Option<Floated<L>>, Full> {
        let (player, paying) = (self.player, self.paying(s, t));
        // The tapped permanents the cost could untap, each token of a stack counted.
        let tapped = |s: &State<L>| {
            let (itself, action) = (self.source.slot, CostAction::Untap);
            let able = parts::candidates_through(s, t, player, itself, action, chosen, words);
            s.each_token(able).count()
        };
        let candidates =
            mana::manual_candidates(s, t, player, ManaCost::NONE, paying, Bitboard::EMPTY)?;
        for &option in candidates.iter() {
            let untapped_by_cost = option.slot().is_some_and(|slot| {
                !self.exclude.contains(slot)
                    && s.permanent_at(slot).is_some()
                    && !s.object(slot).is_tapped()
                    && s.controller(slot) == player
                    && chosen.filter.matches(s, t, slot, player, &words)
            });
            if !untapped_by_cost {
                continue;
            }
            let after = simulate(s, t, |after, sink| {
                mana::manual_float(after, t, sink, player, option)
            })?;
            // A token of a stack is tapped in a slot of its own, so the count says whether the
            // untap part came nearer.
            if tapped(&after) > tapped(s) && self.mana_payable(&after, t, cost)? {
                return Ok(Some((option, after)));
            }
        }
        Ok(None)
    }

    /// Whether some plan pays `cost`, whatever it leaves of the other costs.
    fn mana_payable(
        &self,
        s: &State<L>,
        t: &GameTable,
        cost: PaymentCost<L>,
    ) -> Result<bool, Full> {
        let (player, exclude, paying) = (self.player, self.exclude, self.paying(s, t));
        let (spends, matched) = self.matching_cost(s, t, cost)?;
        for mut way in spends.ways(matched).chain([cost]) {
            let plans = mana::plans_matching(s, t, player, &mut way, exclude, paying, |way| {
                mana::plans(s, t, &mut Sink::off(), player, way, exclude, true, paying)
            })?;
            if !plans.is_empty() {
                return Ok(true);
            }
        }
        Ok(false)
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

/// Activates the mana abilities [`ActivationPayment::untap_float`] asks for before `cost` is paid
/// for the ability on top of the stack, for a payment that chooses its sources itself and found no
/// way to pay. Whether it activated any.
#[cold]
#[inline(never)]
pub(in crate::casting) fn float_for_untaps<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    cost: PaymentCost<L>,
) -> Result<bool, Full> {
    let Some(payment) = ActivationPayment::of_entry(s, t, top(s), cost, c) else {
        return Ok(false);
    };
    let mut floated = false;
    while let Some(option) = payment.untap_float(s, t, cost)? {
        mana::manual_float(s, t, sink, c.player, option)?;
        crate::continuous::layers::refresh(s, t, sink)?;
        floated = true;
    }
    Ok(floated)
}
