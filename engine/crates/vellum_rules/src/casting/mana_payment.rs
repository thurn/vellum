//! Chooses mana payments for spells and abilities and preserves the resources for their other costs.
//!
//! Implements: none. Checks the complete payment required by the enclosing casting module.

use crate::bitboard::Bitboard;
use crate::card::{Castings, Cost, CostPart, Face, FaceIx, Prompt, Purpose};
use crate::continuous::rule_change::color_as;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::{self, Funds, Paying, Plans};
use crate::replacement::event::Sink;
use crate::state::{
    CastStep, Casting, OutletPayment, RuleKind, StackEntry, StackItem, State, Zone,
};
use crate::table::{Capability, GameTable, is_unlimited};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::layout::PaymentCost;

use super::activation_payment::{self, ActivationPayment};
use super::added_part::Owed;
use super::convoke;
use super::costs::{From, spent_by_entry, total_cost};
use super::delve;
use super::for_objects::ForObjects;
use super::outlets;
use super::owed;
use super::parts;
use super::splice;
use super::steps::{advance, after_mana, top};

/// A spell whose other costs can use one of the permanents that pays its mana, or one of the
/// cards of a graveyard or hand that a mana ability takes.
/// See [CR 601.2g], "Mana abilities must be activated before costs are paid," and
/// [CR 601.2h], "Partial payments are not allowed."
///
/// Where the spell's additional cost is a choice of costs that has been made (see CR 601.2b),
/// the chosen alternative's parts must be payable once the mana is: a creature sacrificed for
/// mana can't then be blighted.
///
/// [CR 601.2g]: https://yawgatog.com/resources/magic-rules/#R6012g
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub(super) struct PermanentCost<L: Layout> {
    player: Seat,
    slot: L::Slot,
    face: &'static Face,
    costs: Castings,
    /// The alternative of the face's choice of costs that is paid, once chosen.
    chosen: Option<&'static Cost>,
    /// The cards in hand or permanents a mana ability must leave for "discard X cards" or
    /// "sacrifice X creatures", or for the half of its caster's permanents that a spell takes
    /// (see CR 601.2h), or the counters that "blight X" puts on a creature it must leave.
    x_objects: u64,
    /// The announced number of nonmana squad payments whose objects a mana ability must leave.
    squad_times: u64,
    /// What other permanents add to the cost of the spell ([`super::added_part`]), if anything.
    added: Option<Box<Owed<L>>>,
}

impl<L: Layout> PermanentCost<L> {
    fn of(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: &'static Face,
        costs: Castings,
        choice: Option<u8>,
    ) -> Option<Self> {
        let added = Owed::of_spell(s, t, player, slot, face, costs);
        if added.is_none() && splice::no_cost_parts(s, t, slot, face, costs) {
            return None;
        }
        let chosen = choice.and_then(|index| {
            super::cost_choice::among(face.additional_cost).get(usize::from(index))
        });
        let shares = added.is_some()
            || splice::cost_parts(s, t, slot, face, costs).any(CostPart::requires_permanent)
            || (t.can(Capability::CardOutlet) && takes_cards(s, t, slot, face, costs))
            || takes_from_hand(s, t, slot, face, costs);
        shares.then_some(Self {
            player,
            slot,
            face,
            costs,
            chosen,
            x_objects: parts::half_up::counted(s, t, player, slot, face, costs).unwrap_or(0),
            squad_times: 0,
            added,
        })
    }

    #[inline]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face of the spell being paid for"
    )]
    /// The spell `entry`, paying the alternative at `choice` of its choice of costs, if made.
    pub(super) fn of_entry(
        s: &State<L>,
        t: &GameTable,
        entry: &StackEntry<L>,
        choice: Option<u8>,
    ) -> Option<Self> {
        if !t.can_either(Capability::UsesPermanentToCast, Capability::CardOutlet)
            && !t.can(Capability::HandMana)
        {
            return None;
        }
        let StackItem::Spell {
            card, face, costs, ..
        } = entry.item
        else {
            return None;
        };
        let face = t.def(card).face(face);
        let (player, slot) = (entry.controller(), entry.spell()?.slot);
        Self::of(s, t, player, slot, face, costs, choice)
            .or_else(|| {
                // A spell on the stack may owe objects for its modes or nonmana squad cost too.
                (shares_escalate(t, face, costs)
                    || parts::squad::shares_permanent_or_cards(t, face))
                .then_some(Self {
                    player,
                    slot,
                    face,
                    costs,
                    chosen: None,
                    x_objects: 0,
                    squad_times: 0,
                    added: None,
                })
            })
            .map(|other| other.with_x(entry))
    }

    /// Sets the announced nonmana squad payment count to keep resources for.
    pub(super) fn with_squad(self, squad_times: u64) -> Self {
        Self {
            squad_times,
            ..self
        }
    }

    /// A probe of a different X reuses the payment's other parts.
    pub(super) fn with_x(&self, entry: &StackEntry<L>) -> Self {
        let takes_x = self.face.additional_cost.iter().any(CostPart::bounds_x)
            || self
                .costs
                .listed(self.face)
                .any(|option| option.parts().iter().any(CostPart::moves_x_objects));
        // A half is what the spell keeps of it once its cost is locked in, which is never less than
        // the half of what a mana ability has left since. Before that the entry keeps none.
        let x_objects = if takes_x {
            entry.x.to_u64()
        } else if self.x_objects > 0 {
            self.x_objects.max(entry.x.to_u64())
        } else {
            0
        };
        Self {
            x_objects,
            added: (self.added.as_ref()).map(|added| added.with_x(entry.x.to_u64())),
            ..*self
        }
    }

    pub(super) fn payable(
        &self,
        s: &State<L>,
        t: &GameTable,
        mana: PaymentCost<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
    ) -> Result<bool, Full> {
        self.payable_within(
            s,
            t,
            mana,
            exclude,
            paying,
            outlets::most_activations::<L>(mana),
        )
    }

    /// Whether the spell can be paid for with its delve, convoke or improvise beside a part that taps
    /// a number of permanents, which are kept for it ([`parts::kept`]): the player pays the mana
    /// `mana` with other objects, and with mana that neither those kept nor any in `exclude` make. A
    /// player with an outlet, which could take one of those kept, is not offered it. So is a spell
    /// that other permanents add a sacrifice to, whatever parts of its own it has.
    #[cold]
    #[inline(never)]
    fn payable_with_objects(
        &self,
        s: &State<L>,
        t: &GameTable,
        face_index: FaceIx,
        mana: ForObjects<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
    ) -> Result<bool, Full> {
        let (player, slot, face, costs) = (self.player, self.slot, self.face, self.costs);
        if (self.added.is_none()
            && parts::kept::reserved(s, t, player, slot, face, costs).is_empty())
            || outlets::offered(s, t, player)
            || !self.rest_is_payable(s, t)?
        {
            return Ok(false);
        }
        // The tokens kept are parted from a stack of more of them as the spell is cast.
        let mut parted = s.clone();
        parts::kept::set_apart(&mut parted, t, &mut Sink::off(), player, slot, face, costs)?;
        let s = &parted;
        let kept = parts::kept::reserved(s, t, player, slot, face, costs) | exclude;
        let funds = Funds::of(s, t, player)?;
        if delve::delves(s, t, player, slot, face) {
            return Ok(delve::delve_pays(
                s, t, &funds, player, slot, face_index, costs, mana, paying, kept,
            ));
        }
        Ok(
            convoke::part_of(s, t, player, slot, face).is_some_and(|index| {
                let rest = convoke::Rest::NOTHING;
                convoke::convoke_pays(s, t, &funds, player, index, mana, paying, kept, rest)
            }),
        )
    }

    /// Whether the counters that lower the cost of a spell with delve, convoke or improvise are left
    /// to pay it, where the caller has found that those keywords cover its mana. What they spend
    /// keeps its counters, so the spell is offered where the counters that no mana ability could take
    /// are enough.
    #[cold]
    #[inline(never)]
    fn keeps_counters_beside_objects(&self, s: &State<L>, t: &GameTable) -> Result<bool, Full> {
        let (player, slot, face, costs) = (self.player, self.slot, self.face, self.costs);
        Ok(super::payment_keywords::of(s, t, player, slot, face)
            .intersects(super::legal::OBJECT_PAYMENT_KEYWORDS)
            && !outlets::offered(s, t, player)
            && parts::squad::counters_mana_leaves(s, t, player, slot, face, costs)
                >= self.squad_times
            && self.rest_is_payable(s, t)?)
    }

    /// [`Self::payable`] with at most `activations` outlet activations before the payment.
    fn payable_within(
        &self,
        s: &State<L>,
        t: &GameTable,
        mana: PaymentCost<L>,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
        activations: u64,
    ) -> Result<bool, Full> {
        if !self.rest_is_payable(s, t)? {
            return Ok(false);
        }
        if mana.is_zero() {
            return Ok(true);
        }
        let mut as_paid = mana;
        if !self
            .plans(s, t, &mut Sink::off(), &mut as_paid, exclude, true, paying)?
            .is_empty()
        {
            return Ok(true);
        }
        // No plan pays it now, but activating outlets first might: try each first step. That
        // search clones the state for every outlet, permanent and color at every depth, so
        // a cost no order of activations pays would cost every order of every permanent an
        // outlet could take. A payment that must also leave the other costs payable is one
        // of the payments `mana::payable` counts, outlets included, so where that says no,
        // nothing here can say yes.
        if activations > 0
            && outlets::offered(s, t, self.player)
            && mana::payable(s, t, self.player, mana, exclude, paying)?
        {
            let keeps = |after: &State<L>, cost| {
                self.payable_within(after, t, cost, exclude, paying, activations - 1)
            };
            return outlets::payable_through(s, t, self.player, mana, exclude, paying, &keeps);
        }
        Ok(false)
    }

    /// Whether every part of the cost but its mana can be paid in `s`.
    pub(super) fn rest_is_payable(&self, s: &State<L>, t: &GameTable) -> Result<bool, Full> {
        let (player, slot, face, costs) = (self.player, self.slot, self.face, self.costs);
        Ok(parts::spell_payable(s, t, player, slot, face, costs)?
            && (self.x_objects == 0
                || parts::x_payable(s, t, player, slot, face, costs, self.x_objects)?)
            && (self.squad_times == 0
                || parts::squad::payable(s, t, player, slot, face, costs, self.squad_times)?)
            && self.added.as_ref().is_none_or(|added| added.payable(s, t))
            && self.chosen.is_none_or(|cost| {
                parts::alternative_payable(s, t, player, slot, face, costs, cost)
            }))
    }

    #[allow(clippy::too_many_arguments)]
    fn plans(
        &self,
        s: &State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        cost: &mut PaymentCost<L>,
        exclude: Bitboard<L::Slot>,
        greedy: bool,
        paying: Paying<L>,
    ) -> Result<Plans<L>, Full> {
        mana::plans_matching(s, t, self.player, cost, exclude, paying, |cost| {
            self.plans_for(s, t, sink, cost, exclude, greedy, paying)
        })
    }

    /// [`Self::plans`] for one cost without monocolored hybrid symbols.
    #[allow(clippy::too_many_arguments)]
    fn plans_for(
        &self,
        s: &State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        cost: PaymentCost<L>,
        exclude: Bitboard<L::Slot>,
        greedy: bool,
        paying: Paying<L>,
    ) -> Result<Plans<L>, Full> {
        // A mana ability may remove counters that this cost takes, so a plan that sacrifices
        // nothing is checked too.
        if self.takes_counters(s, t)
            || self.added.as_ref().is_some_and(|added| !added.survives_taps())
            || takes_from_hand(s, t, self.slot, self.face, self.costs)
            || (t.can(Capability::HandMana) && shares_escalate(t, self.face, self.costs))
            || (self.squad_times > 0
                && t.can_either(Capability::HandMana, Capability::CardOutlet)
                && parts::squad::shares_permanent_or_cards(t, self.face))
            // A permanent tapped for mana can't be tapped for the replicate cost too.
            || (self.squad_times > 0 && parts::squad::taps(t, self.face))
        {
            self.plans_checking::<true>(s, t, sink, cost, exclude, greedy, paying)
        } else {
            self.plans_checking::<false>(s, t, sink, cost, exclude, greedy, paying)
        }
    }

    /// The plans after which the rest of the cost can be paid. With `CHECK_ALL`, every plan is
    /// checked, and else those that use up a permanent.
    #[allow(clippy::too_many_arguments)]
    fn plans_checking<const CHECK_ALL: bool>(
        &self,
        s: &State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        cost: PaymentCost<L>,
        exclude: Bitboard<L::Slot>,
        greedy: bool,
        paying: Paying<L>,
    ) -> Result<Plans<L>, Full> {
        mana::plans_accepting::<L, true, CHECK_ALL>(
            s,
            t,
            sink,
            self.player,
            cost,
            exclude,
            greedy,
            paying,
            |sources, plan| {
                let mut after = s.clone();
                crate::coverage::without_recording(|| {
                    let mut sink = Sink::off();
                    mana::pay_from_sources(
                        &mut after,
                        t,
                        &mut sink,
                        self.player,
                        cost,
                        sources,
                        plan,
                        paying,
                    )?;
                    crate::continuous::layers::refresh(&mut after, t, &mut sink)
                })?;
                self.rest_is_payable(&after, t)
            },
        )
    }

    /// Whether the spell takes counters from among permanents
    /// ([`CostPart::removes_counters_among`]) in a game with a mana ability that could take
    /// them first.
    fn takes_counters(&self, s: &State<L>, t: &GameTable) -> bool {
        t.can(Capability::PricedMana)
            && (self.squad_times > 0 && parts::squad::removes_counters(self.face)
                || splice::cost_parts(s, t, self.slot, self.face, self.costs)
                    .any(CostPart::removes_counters_among))
    }
}

/// Whether escalate paid with objects ([`parts::escalate`]) may take a permanent or a card that a
/// mana ability takes too, so that what the mana leaves must be checked.
#[inline]
fn shares_escalate(t: &GameTable, face: &Face, costs: Castings) -> bool {
    parts::escalate::part_of(t, face, costs).is_some_and(|part| {
        part.requires_permanent()
            || (t.can_either(Capability::CardOutlet, Capability::HandMana)
                && part.takes_from(Zone::Hand))
    })
}

/// A mana ability can exile the only card the caster could discard, exile or reveal from
/// their hand, including for one alternative of a choice of costs (see CR 601.2g, CR 601.2h).
pub(super) fn takes_from_hand<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    t.can(Capability::HandMana)
        && splice::cost_parts(s, t, slot, face, costs).any(|part| part.takes_from(Zone::Hand))
}

/// Whether casting `face` with `costs` takes cards from a graveyard or a hand, which a mana ability
/// may take first ([`Capability::CardOutlet`]).
#[cold]
#[inline(never)]
fn takes_cards<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &'static Face,
    costs: Castings,
) -> bool {
    splice::cost_parts(s, t, slot, face, costs)
        .any(|part| part.takes_from(Zone::Graveyard) || part.takes_from(Zone::Hand))
}

/// Checks the full cost with the same alternative `choice` that contributed to `mana`.
/// Mana abilities must leave enough life for symbols paid with life (`life`) and
/// for the targets being tried (`target_life`), and `counters` counters for a cost that removing
/// them lowers ([`super::counters_for_less`]). `once` is what an effect that serves one spell lets the
/// player spend ([`super::one_spell`]).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn whole_cost_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face_index: FaceIx,
    face: &'static Face,
    costs: Castings,
    from: From,
    mana: PaymentCost<L>,
    exclude: Bitboard<L::Slot>,
    choice: Option<u8>,
    life: u16,
    target_life: u8,
    counters: u64,
    once: Option<super::any_mana::Spends>,
) -> Result<bool, Full> {
    let life = life.saturating_add(target_life.into());
    // No mode is chosen yet, so nothing is owed for escalate.
    let other = PermanentCost::of(s, t, player, slot, face, costs, choice).or_else(|| {
        (counters > 0).then_some(PermanentCost {
            player,
            slot,
            face,
            costs,
            chosen: None,
            x_objects: 0,
            squad_times: 0,
            added: None,
        })
    });
    let Some(other) = other.map(|other| other.with_squad(counters)) else {
        return parts::spell_payable(s, t, player, slot, face, costs);
    };
    let paying = Paying::casting(s, t, slot, face_index)
        .cast_by(s, t, player)
        .for_costs(t, face, costs, from.free())
        .with_tap_cost(s, t, slot, face_index, face, costs)
        // The least X, 0, takes no life.
        .owing_all(
            owed::of_face(t, face, costs, 0)
                .and_life(life)
                .and_life(super::commander::life_owed(s, t, player, slot).into())
                .and_life(
                    super::graveyard::life_to_begin(s, t, player, slot, face_index, costs, 0)
                        .into(),
                ),
        );
    let mana = super::legal::permitted(s, t, player, slot, face_index, from, mana, once);
    let paying = mana.paying(t, paying);
    Ok(
        other.payable(s, t, mana.by_mana(s, t, player, || paying), exclude, paying)?
            || t.can(Capability::PaysWithObjects)
                && (other.payable_with_objects(s, t, face_index, mana, exclude, paying)?
                    || counters > 0 && other.keeps_counters_beside_objects(s, t)?),
    )
}

/// Finds plans for the spell or ability `c` casts, on top of the stack, that leave the other
/// costs payable, with the alternative `c` chose of a choice of costs. A plan excludes a source the cost itself taps or sacrifices
/// ([`spent_by_entry`]). On success, `cost` is set to the requirement the payment matcher
/// used for these plans.
#[inline]
pub(super) fn plans<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    cost: &mut PaymentCost<L>,
    greedy: bool,
) -> Result<Plans<L>, Full> {
    if !super::costs::counts(t, top(s)) {
        return plans_permitted(s, t, sink, c, cost, greedy);
    }
    let ways = super::costs::most_counted_first(t, top(s), *cost);
    let last = ways.len() - 1;
    for (place, mut way) in ways.into_iter().enumerate() {
        let plans = plans_permitted(s, t, sink, c, &mut way, greedy)?;
        if place == last || !plans.is_empty() {
            *cost = way;
            return Ok(plans);
        }
    }
    unreachable!("the cost itself is the last way to pay it")
}

/// [`plans`] for one way to pay for X.
#[inline]
fn plans_permitted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    cost: &mut PaymentCost<L>,
    greedy: bool,
) -> Result<Plans<L>, Full> {
    if t.rules_of(RuleKind::SpendAsAnyColorForAnything).is_empty() {
        return plans_as(s, t, sink, c, cost, greedy);
    }
    plans_with_color_as(s, t, sink, c, cost, greedy)
}

/// The colors where the player who casts the spell or activates the ability `entry` may spend mana
/// of the first on a spell as though it were mana of the others. An ability's own payment reads its
/// permission ([`ActivationPayment`]).
#[inline]
fn color_as<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<(vellum_card::ManaColor, vellum_card::Colors)> {
    if t.rules_of(RuleKind::SpendAsAnyColorForAnything).is_empty() {
        return None;
    }
    entry.spell().and_then(|spell| s.paid_with_color_as(spell))
}

/// [`plans`] in a game where a rule change may let a player spend mana of one color on a spell as
/// though it were mana of another. Mana is spent as mana of its own color where that pays the cost
/// ([`color_as::own_color_first`]). Otherwise it is the
/// way to pay the cost that uses the least ([`vellum_card::ManaCost::ways_with_color_as`]).
#[cold]
#[inline(never)]
fn plans_with_color_as<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    cost: &mut PaymentCost<L>,
    greedy: bool,
) -> Result<Plans<L>, Full> {
    let entry = top(s);
    let Some((from, to)) = color_as(s, t, entry).filter(|_| cost.phyrexian() == 0) else {
        return plans_as(s, t, sink, c, cost, greedy);
    };
    let mut printed = ForObjects::of_entry(s, t, entry, c, *cost, None)?.cost;
    if color_as::own_color_first(s, c.player, from) {
        let plans = plans_as(s, t, sink, c, &mut printed, greedy)?;
        if !plans.is_empty() {
            *cost = printed;
            return Ok(plans);
        }
    }
    let ways: Vec<_> = printed.ways_with_color_as(from, to).collect();
    let (player, exclude) = (c.player, spent_by_entry(s, t, entry));
    let paying = owed::paying(s, t, c);
    mana::plans_among(s, t, player, cost, &ways, exclude, paying, &mut |way| {
        let mut way = way;
        plans_as(s, t, sink, c, &mut way, greedy)
    })
}

/// [`plans`] for the symbols of `cost` as they are.
#[inline]
fn plans_as<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    cost: &mut PaymentCost<L>,
    greedy: bool,
) -> Result<Plans<L>, Full> {
    let entry = top(s);
    let paying = owed::paying(s, t, c);
    // The player who helps with assist pays none of the caster's other costs.
    if c.assisting().is_some() {
        let none = Bitboard::EMPTY;
        return mana::plans_matching(s, t, c.player, cost, none, paying, |cost| {
            mana::plans(s, t, sink, c.player, cost, none, greedy, paying)
        });
    }
    if let Some(payment) = ActivationPayment::of_entry(s, t, entry, *cost, c) {
        return payment.plans(s, t, sink, cost, greedy);
    }
    let exclude = spent_by_entry(s, t, entry);
    if let Some(other) = PermanentCost::of_entry(s, t, entry, c.cost_choice()) {
        return other
            .with_squad(c.replicates.to_u64())
            .plans(s, t, sink, cost, exclude, greedy, paying);
    }
    let player = entry.controller();
    mana::plans_matching(s, t, player, cost, exclude, paying, |cost| {
        mana::plans(s, t, sink, player, cost, exclude, greedy, paying)
    })
}

/// The plans that the open payment question of a cast or an activation offers, found once so that
/// several of its answers can each be paid from the state that asked it
/// ([`crate::engine::apply_each`]).
pub(crate) struct OpenPlans<L: Layout> {
    plans: Plans<L>,
    /// The cost the plans pay ([`plans`] sets it).
    cost: PaymentCost<L>,
}

impl<L: Layout> OpenPlans<L> {
    /// The plans `c` offers at [`CastStep::Plan`] or [`CastStep::PlanAfterMana`] in `s`.
    pub(crate) fn find(
        s: &State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        c: &Casting<L>,
    ) -> Result<Self, Full> {
        let mut cost = total_cost(s, t, top(s), c)?;
        let plans = plans(s, t, sink, c, &mut cost, false)?;
        Ok(Self { plans, cost })
    }

    /// Pays with the plan at `index` and goes on with the cast, in the state the plans were
    /// found in or a copy of it.
    pub(crate) fn pay(
        &self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        c: Casting<L>,
        index: usize,
    ) -> Result<(), Full> {
        let paying = owed::paying(s, t, &c);
        let exclude = spent_by_entry(s, t, top(s));
        let plan = self.plans.get(index).expect("an offered plan");
        let paid = mana::pay(s, t, sink, c.player, self.cost, exclude, plan, paying)?;
        super::spent::record(s, t, sink, &c, paid)?;
        after_mana(s, t, sink, c)
    }
}

/// Offers the next choices of a manual mana payment.
pub(super) fn manual_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    remaining: PaymentCost<L>,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let list = if activation_payment::needs_planner(t) {
        let printed = total_cost(s, t, entry, c)?;
        if let Some(payment) = ActivationPayment::of_entry(s, t, entry, printed, c) {
            payment.manual_options(s, t, printed, remaining)?
        } else {
            options(s, t, entry, c, remaining)?
        }
    } else {
        options(s, t, entry, c, remaining)?
    };
    let prompt = Prompt::new(Purpose::Mana).cost(remaining.prompt_cost());
    Ok(Decision::options(
        c.player,
        DecisionKind::ManaPayment,
        list,
        prompt,
    ))
}

/// Applies one answer to a manual mana payment.
pub(super) fn perform_manual<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    remaining: PaymentCost<L>,
    option: Opt<L>,
) -> Result<(), Full> {
    let option = mana::ManualOption::from_opt(option).expect("a manual payment option");
    if let mana::ManualOption::Activate { slot, ability } = option
        && super::outlets::is_outlet(s, t, slot, ability)
    {
        let payment = OutletPayment::Manual(remaining);
        return super::outlets::begin_outlet(s, t, sink, c, slot, ability, payment, false);
    }
    let entry = top(s);
    let paying = owed::paying(s, t, &c);
    // What the option pays, and what it leaves of the cost beside.
    let (mut asked, mut beside) = (remaining, None);
    let colors = color_as(s, t, entry);
    if let Some(ways) = super::costs::ways_by_hand(s, t, entry, &c, remaining, colors)? {
        let opt = Opt::from(option);
        for way in ways {
            if (options_as(s, t, entry, &c, way)?.iter()).any(|&offered| offered == opt) {
                asked = way;
                break;
            }
        }
    }
    if activation_payment::needs_planner(t) {
        let printed = total_cost(s, t, entry, &c)?;
        if let Some(payment) = ActivationPayment::of_entry(s, t, entry, printed, &c) {
            let mana::ManualOption::Pool(color) = option else {
                mana::manual_float(s, t, sink, c.player, option)?;
                return advance(s, t, sink, c);
            };
            let (unit, rest) =
                (payment.pool_unit(s, t, remaining, color)?).expect("an offered payment");
            (asked, beside) = (unit, Some(rest));
        }
    }
    let before = super::outlets::Before::of(s, t, c.player, paying)?;
    let (left, color) = mana::manual_pay(s, t, sink, c.player, asked, option, paying)?;
    debug_assert!(beside.is_none() || left.is_zero(), "one mana pays its part");
    let remaining = beside.unwrap_or(left);
    if let Some(color) = color {
        super::spent::record_one(s, t, sink, &c, color)?;
    }
    let remaining = super::outlets::spend_step(s, t, sink, &c, before, remaining)?;
    if remaining.is_zero() {
        return after_mana(s, t, sink, c);
    }
    c.step = CastStep::Manual { remaining };
    advance(s, t, sink, c)
}

/// The options of a manual payment of `remaining` ([`options_as`]), whichever way to pay it they
/// begin where mana of one color may be spent as though it were mana of another.
pub(super) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    remaining: PaymentCost<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let colors = color_as(s, t, entry);
    let Some(ways) = super::costs::ways_by_hand(s, t, entry, c, remaining, colors)? else {
        return options_as(s, t, entry, c, remaining);
    };
    let mut all: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for way in ways {
        for &option in options_as(s, t, entry, c, way)?.iter() {
            if !all.iter().any(|&offered| offered == option) {
                all.push(option)?;
            }
        }
    }
    Ok(all)
}

/// A manual payment for the casting `c` may activate a mana ability only if the rest can
/// still be paid, with the alternative of a choice of costs that `c` chose.
fn options_as<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    remaining: PaymentCost<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let player = c.player;
    let paying = owed::paying(s, t, c);
    // One paid with the mana of lands alone judges each step there too.
    if super::outlets::offered(s, t, player) || paying.spends_all_made() {
        return super::outlets::manual_options(s, t, c, remaining, paying);
    }
    let exclude = spent_by_entry(s, t, entry);
    let options = mana::manual_options(s, t, player, remaining, exclude, paying)?;
    let Some(other) = PermanentCost::of_entry(s, t, entry, c.cost_choice())
        .filter(|_| c.assisting().is_none())
        .map(|other| other.with_squad(c.replicates.to_u64()))
    else {
        return Ok(mana::ManualOption::<L>::into_opts(options));
    };
    let mut allowed: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &option in options.iter() {
        let mut after = s.clone();
        let rest = crate::coverage::without_recording(|| {
            let mut sink = Sink::off();
            let rest =
                mana::manual_pay(&mut after, t, &mut sink, player, remaining, option, paying)?.0;
            crate::continuous::layers::refresh(&mut after, t, &mut sink)?;
            Ok(rest)
        })?;
        if other.payable(&after, t, rest, exclude, paying)? {
            allowed.push(option.into())?;
        }
    }
    Ok(allowed)
}

/// The option a payment where the payer controls an outlet takes without asking, if `alone`
/// (under `Payment::Greedy`, or with one option and no stop that asks): the first option that
/// neither untaps a permanent nor may be taken again without end. Each other option taps a permanent, sacrifices one or removes a
/// counter, so a run of options taken without asking ends. A {Q} ability undoes a tap, and so
/// needs a tapped permanent (see [CR 107.6]): "A permanent that's already untapped can't be
/// untapped again to pay the cost."
/// Under Greedy, Outlet Scarecrow, "{2}, {Q}: Add one mana of any color.", which Cryptolith Rite
/// lets tap for one mana, was tapped and untapped as the first option without end beside an
/// outlet that could pay, and the stack overflowed. With only such options, `None`: the payer
/// is asked. A mana ability that can be activated any number of times for mana
/// ([`is_unlimited`]), as "{1}: Add one mana of any color.", would run without end too. An option
/// that may give the mana to another player ([`outlets::gives_mana`]) is never taken unasked either.
///
/// [CR 107.6]: https://yawgatog.com/resources/magic-rules/#R1076
pub(super) fn taken_alone<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    options: &L::Queue<Opt<L>, OPTIONS>,
    alone: bool,
) -> Option<Opt<L>> {
    let repeats = |option: Opt<L>| {
        let Opt::Activate { slot, ability } = option else {
            return false;
        };
        (s.abilities(t, slot)).any(|(id, a)| {
            id == ability && (a.cost().untaps() || (is_unlimited(a) && !a.cost().mana.is_zero()))
        })
    };
    (options.as_slice().iter().copied())
        .filter(|_| alone)
        .find(|&option| !repeats(option) && !outlets::gives_mana(s, t, option))
}
