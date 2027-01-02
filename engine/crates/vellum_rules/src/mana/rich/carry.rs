//! Carrying out a rich plan: the plain sources it taps and the activations of its sequence,
//! in an order the board allows.
//!
//! Implements: none. Carries out the plans the parent module makes.

use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number, UnsignedNumber};

use crate::card::{AbilityIx, Limit, ManaColor, ObjectAbility};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::unspent::settle_unspent;
use crate::replacement::event::{self, Sink};
use crate::state::{AbilityRef, PendingTrigger, State, TriggeredAbility};
use crate::table::{Capability, GameTable};
use vellum_kernel::reference::Permanent;

use super::super::firsts::FirstUse;
use super::super::pay::printed::Which;
use super::super::pay::{
    activate_as, activate_consuming, activate_restricted, human_taps, payment_members,
    tapped_source,
};
use super::super::remembered::{self, Paying};
use super::super::resolved;
use super::super::solver::Plan;
use super::super::sources::{Sources, allowed};
use super::super::{KINDS, graveyard, hand};
use super::{RichActivation, Sequence, Step};

/// Carries out a rich plan's sequence inside the payment's event group (`mana::pay`).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::mana) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    sources: &Sources<L>,
    plan: &Plan<L>,
    seq: &Sequence<L::Mana>,
    mut paying: Paying<L>,
) -> Result<[L::Mana; KINDS], Full> {
    let mut spent = seq.final_spend;
    if plan.remembered != 0 {
        for (i, &(at, kind, _)) in sources.remembered().iter().enumerate().rev() {
            if plan.remembered & (1 << i) != 0 {
                remembered::spend(s, t, player, usize::from(at), paying)?;
                spent[usize::from(kind)] = spent[usize::from(kind)]
                    .checked_add(L::Mana::ONE)
                    .ok_or(Full::here())?;
            }
        }
    }
    let order = order(sources, plan, seq, sources.pool(s, player));
    let Some(order) = order else {
        debug_assert!(false, "a planned payment has an order");
        return Err(Full::here());
    };
    let mut slots = Slots::of(s, t, sources, plan, seq, player)?;
    let mut steps = Steps {
        sources,
        restricted_spend: seq.restricted_spend,
        colored_spend: seq.colored_spend,
        spent: &mut spent,
    };
    for op in order {
        match op {
            Op::Step(at) => {
                let step = &seq.steps[at];
                let extra = &sources.extras[usize::from(step.extra)];
                if super::paid_life::carry_out(s, t, sink, player, extra, step)? {
                    continue;
                }
                let slot = slots.step(s, t, sink, sources, step)?;
                steps.carry_out(s, t, sink, player, slot, paying, step)?;
            }
            Op::Plain(at) => {
                let (ci, color_ix) = seq.plain[at];
                let slot = slots.plain(usize::from(ci));
                let c = &sources.classes()[usize::from(ci)];
                let color = ManaColor::ALL[usize::from(color_ix)];
                if c.is_hand() {
                    // Leave the mana in the pool for a later activation's price or the final
                    // cost.
                    hand::activate(s, t, sink, player, slot, color)?;
                } else if c.is_restricted() {
                    activate_restricted(s, t, sink, tapped_source(s, slot), color, paying)?;
                    let last = s.player(player).remembered_mana().len() - 1;
                    remembered::spend(s, t, player, last, paying)?;
                    steps.spent[usize::from(color_ix)] = steps.spent[usize::from(color_ix)]
                        .checked_add(c.amount.into())
                        .ok_or(Full::here())?;
                } else {
                    let permanent = tapped_source(s, slot);
                    activate_class(s, t, sink, sources, usize::from(ci), permanent, color)?;
                }
            }
        }
    }
    let rem_spend = steps.restricted_spend;
    debug_assert_eq!((rem_spend, steps.colored_spend), ([0; KINDS], [0; KINDS]));
    for (k, &n) in seq.final_spend.iter().enumerate() {
        if !n.is_zero() {
            remembered::spend_planned(s, t, player, ManaColor::ALL[k], n, &mut paying)?;
        }
    }
    debug_assert!(sources.is_limited() || s.player(player).mana().amounts() == plan.left);
    Ok(spent)
}

/// The permanents a plan's plain taps and steps use, handed out in the order the payment
/// asks for them.
pub(super) struct Slots<L: Layout> {
    class: Vec<Vec<L::Slot>>,
    class_used: Vec<usize>,
    extra: Vec<Vec<L::Slot>>,
    extra_used: Vec<usize>,
    /// Of each extra, the token last taken off a stack for an ability that each token may activate
    /// several times ([`Slots::with_uses`]).
    peeled: Vec<Option<L::Slot>>,
}

impl<L: Layout> Slots<L> {
    pub(super) fn of(
        s: &State<L>,
        t: &GameTable,
        sources: &Sources<L>,
        plan: &Plan<L>,
        seq: &Sequence<L::Mana>,
        player: Seat,
    ) -> Result<Self, Full> {
        let human = s.profile().taps_mana.contains(player);
        // One count per class. `CLASSES` bounds the classes only in `Small`: a `Large` payer
        // may control more kinds of source, as a Lands deck with seventeen different lands
        // does.
        let mut class = vec![Vec::new(); sources.classes().len()];
        for (i, c) in sources.classes().iter().enumerate() {
            let n = plan.taps[i];
            if n != 0 {
                class[i] = payment_members(s, c, n, human)?.as_slice().to_vec();
            }
        }
        let mut extra_counts = vec![0u8; sources.extras.len()];
        for step in &seq.steps {
            extra_counts[usize::from(step.extra)] += 1;
        }
        let mut extra = Vec::with_capacity(sources.extras.len());
        for (i, e) in sources.extras.iter().enumerate() {
            if e.is_paid_life() {
                extra.push(Vec::new());
                continue;
            }
            if e.repeats {
                let n = extra_counts[i];
                if let Some(slots) = super::super::limits::least_activated(s, t, e.members, n) {
                    extra.push(slots);
                    continue;
                }
                let slot = e.members.min(|m| m).expect("an extra has a member");
                extra.push(vec![slot; usize::from(extra_counts[i])]);
                continue;
            }
            // The copies of one card in a graveyard are interchangeable, as those in a hand are.
            let in_graveyard = !e.members.any(|slot| s.object(slot).on_battlefield());
            let slots = if in_graveyard {
                hand::members::<L>(e.members, extra_counts[i])?
            } else if human {
                human_taps(s, e.members, e.count, extra_counts[i])?
            } else {
                s.mana_payment_sources(e.members, extra_counts[i])?
            };
            extra.push(slots.as_slice().to_vec());
        }
        Ok(Self {
            class_used: vec![0; class.len()],
            extra_used: vec![0; extra.len()],
            peeled: vec![None; extra.len()],
            class,
            extra,
        })
    }

    pub(super) fn plain(&mut self, ci: usize) -> L::Slot {
        let slot = self.class[ci][self.class_used[ci]];
        self.class_used[ci] += 1;
        slot
    }

    pub(super) fn step(
        &mut self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        sources: &Sources<L>,
        step: &Step<L::Mana>,
    ) -> Result<L::Slot, Full> {
        let ei = usize::from(step.extra);
        let slot = self.extra[ei][self.extra_used[ei]];
        self.extra_used[ei] += 1;
        let extra = &sources.extras[ei];
        if L::Multiplicity::SUPPORTED && extra.repeats && !extra.unlimited {
            return self.with_uses(s, t, sink, ei, slot, &extra.activations[step.activation]);
        }
        Ok(slot)
    }

    /// The permanent that makes one more activation of the extra `ei`, planned for `slot`. A stack
    /// of tokens whose ability may be activated three times each turn, or removes counters from
    /// itself, is planned for all activations of each token, so a token taken off the stack makes
    /// all of its own before another is taken off.
    #[cold]
    #[inline(never)]
    fn with_uses(
        &mut self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        ei: usize,
        slot: L::Slot,
        act: &RichActivation<L::Mana>,
    ) -> Result<L::Slot, Full> {
        let limit = Limit::ThriceEachTurn;
        let limited = act
            .ability
            .filter(|&id| (s.abilities(t, slot)).any(|(own, a)| own == id && a.limit() == limit));
        if limited.is_none() && act.removes.is_none() {
            return Ok(slot);
        }
        if let Some(one) = self.peeled[ei] {
            let has_uses = limited
                .is_none_or(|ability| s.uses_left_this_turn(t, one, limit, ability) != Some(0));
            let has_counters = act
                .removes
                .is_none_or(|(kind, n)| s.counters_of(one, kind) >= n.into());
            if has_uses && has_counters {
                return Ok(one);
            }
        }
        let one = crate::zones::tokens::stack::split_one(s, sink, slot)?;
        self.peeled[ei] = (one != slot).then_some(one);
        Ok(one)
    }
}

/// One activation of a plan: a plain tap (`Sequence::plain`) or a step (`Sequence::steps`).
#[derive(Clone, Copy, Debug)]
pub(super) enum Op {
    Plain(usize),
    Step(usize),
}

/// The order a plan's activations are made in from `pool`. A mana ability with a condition, as
/// "Activate only if you control three or more artifacts", is planned as the board stood before
/// the payment (see CR 602.5), so it is activated before any source is sacrificed; one with no
/// price needs no mana made before it. One that takes life goes before the plain taps too, some
/// of which deal their controller damage: the plan counted the life as it stood. The plain taps
/// come next, then the steps. The first ability of an artifact this turn goes before those of other
/// artifacts where that one costs less ([`super::super::firsts`]).
///
/// Where a priced source's amount is counted from the game ([`super::recount::applies`]), a
/// source that sacrifices for mana waits until a price needs its mana, or until every other
/// activation is made, so that the counted source counts it (see [CR 605.3a]: "A player may
/// activate an activated mana ability whenever they have priority, whenever they are casting a
/// spell or activating an ability that requires a mana payment, or whenever a rule or effect
/// asks for a mana payment"). `None` if no sacrifice makes the mana a price still lacks.
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
pub(super) fn order<L: Layout>(
    sources: &Sources<L>,
    plan: &Plan<L>,
    seq: &Sequence<L::Mana>,
    pool: [L::Mana; KINDS],
) -> Option<Vec<Op>> {
    let act = |step: &Step<L::Mana>| {
        &sources.extras[usize::from(step.extra)].activations[step.activation]
    };
    // The first ability of an artifact, where that one costs less and has a price: the other
    // artifacts wait until it is paid for.
    let pays_first =
        (seq.steps.iter()).any(|step| act(step).first.is_first() && !act(step).price.is_zero());
    let early = |step: &Step<L::Mana>| {
        let act = act(step);
        let waits = pays_first && act.first != FirstUse::None;
        (act.conditional || !act.toll.is_none() || act.first.is_first())
            && act.price.is_zero()
            && !waits
    };
    let mut order: Vec<Op> = (0..seq.steps.len())
        .filter(|&i| early(&seq.steps[i]))
        .map(Op::Step)
        .collect();
    super::super::firsts::put_first(&mut order, |&op| match op {
        Op::Step(at) => {
            let act = act(&seq.steps[at]);
            (act.first, act.conditional, act.consumed)
        }
        Op::Plain(_) => (FirstUse::None, false, false),
    });
    let rest = (0..seq.steps.len()).filter(|&i| !early(&seq.steps[i]));
    if !super::recount::counts_permanents(sources) {
        order.extend((0..seq.plain.len()).map(Op::Plain));
        order.extend(rest.map(Op::Step));
        return Some(order);
    }
    if pays_first {
        // Which artifacts wait for a sacrifice and which for the first ability is not worked out.
        return None;
    }
    let mut pool = pool.map(UnsignedNumber::to_u64);
    if plan.remembered != 0 {
        for (i, &(_, kind, _)) in sources.remembered().iter().enumerate() {
            if plan.remembered & (1 << i) != 0 {
                let k = usize::from(kind);
                pool[k] = pool[k].saturating_sub(1);
            }
        }
    }
    let add = |pool: &mut [u64; KINDS], op: Op| match op {
        Op::Plain(at) => {
            let (ci, color) = seq.plain[at];
            let c = &sources.classes()[usize::from(ci)];
            if !c.is_restricted() {
                pool[usize::from(color)] += u64::from(c.amount);
            }
        }
        Op::Step(at) => {
            for (p, &m) in pool.iter_mut().zip(&seq.steps[at].made) {
                *p += m.to_u64();
            }
        }
    };
    let sacrifices = |op: Op| match op {
        Op::Plain(at) => sources.classes()[usize::from(seq.plain[at].0)].is_consumed(),
        Op::Step(at) => act(&seq.steps[at]).consumed && seq.steps[at].price_spend == [0; KINDS],
    };
    for &op in &order {
        add(&mut pool, op);
    }
    let (mut waiting, first): (Vec<Op>, Vec<Op>) = (0..seq.plain.len())
        .map(Op::Plain)
        .chain(rest.clone().map(Op::Step))
        .filter(|&op| match op {
            Op::Plain(_) => true,
            Op::Step(at) => seq.steps[at].price_spend == [0; KINDS],
        })
        .partition(|&op| sacrifices(op));
    for op in first {
        add(&mut pool, op);
        order.push(op);
    }
    let priced: Vec<usize> = rest
        .filter(|&i| seq.steps[i].price_spend != [0; KINDS])
        .collect();
    for (idx, &at) in priced.iter().enumerate() {
        if act(&seq.steps[at]).doubles_unspent != 0
            && !priced[idx + 1..].iter().any(|&later| {
                let a = act(&seq.steps[later]);
                a.counted || a.counts_others
            })
        {
            for op in waiting.drain(..) {
                add(&mut pool, op);
                order.push(op);
            }
        }
        let price = seq.steps[at].price_spend;
        while let Some(k) = (0..KINDS).find(|&k| pool[k] < u64::from(price[k])) {
            let makes = |&op: &Op| {
                let mut made = [0; KINDS];
                add(&mut made, op);
                made[k] > 0
            };
            let op = waiting.remove(waiting.iter().position(makes)?);
            add(&mut pool, op);
            order.push(op);
        }
        for (p, &n) in pool.iter_mut().zip(&price) {
            *p -= u64::from(n);
        }
        add(&mut pool, Op::Step(at));
        order.push(Op::Step(at));
    }
    order.extend(waiting);
    Some(order)
}

/// Taps `permanent`, a source of the class `ci`, for the mana of `color` that a plan counted
/// on: the ability of the class's amount where its abilities make two, and otherwise as
/// [`activate_consuming`] does.
pub(super) fn activate_class<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    sources: &Sources<L>,
    ci: usize,
    permanent: Permanent<L>,
    color: ManaColor,
) -> Result<(), Full> {
    let consume = sources.classes()[ci].is_consumed();
    match sources.amount_to_activate(ci) {
        Some(n) => {
            let which = Which::Makes(n);
            activate_as::<L, false>(s, t, sink, permanent, color, consume, which, None)
        }
        None => activate_consuming(s, t, sink, permanent, color, consume),
    }
}

/// The steps of a rich plan's sequence as they are carried out: the restricted mana still to
/// spend on the cost, and what has been spent.
struct Steps<'a, L: Layout> {
    sources: &'a Sources<L>,
    restricted_spend: [u32; KINDS],
    /// Of that, the mana that can't pay generic mana (`mana::colored`), counted apart.
    colored_spend: [u32; KINDS],
    spent: &'a mut [L::Mana; KINDS],
}

impl<L: Layout> Steps<'_, L> {
    /// Activates the permanent in `slot` for `step`'s activation, and spends on the
    /// cost the restricted mana the plan says it spends.
    #[allow(clippy::too_many_arguments)]
    fn carry_out(
        &mut self,
        s: &mut State<L>,
        t: &GameTable,
        sink: &mut Sink<L>,
        player: Seat,
        slot: L::Slot,
        paying: Paying<L>,
        step: &Step<L::Mana>,
    ) -> Result<(), Full> {
        let act = &self.sources.extras[usize::from(step.extra)].activations[step.activation];
        // The plan read the condition before the payment began; nothing it did since may have
        // broken it (see CR 602.5).
        debug_assert!(
            !act.conditional
                || act.ability.is_some_and(|id| {
                    s.abilities(t, slot).any(|(candidate, a)| {
                        candidate == id
                            && allowed(s, t, slot, a, player, || s.ability_words(t, slot, id))
                    })
                }),
            "a mana ability's condition holds as it is activated"
        );
        let before_rem = s.player(player).remembered_mana().len();
        activate_extra_step(
            s,
            t,
            sink,
            player,
            slot,
            act,
            step.price_spend,
            step.made,
            step.restricted_made,
            &paying,
        )?;
        if act.restricted || act.total_reserved() > 0 {
            let after_rem = s.player(player).remembered_mana().len();
            let left = if act.colored {
                &mut self.colored_spend
            } else {
                &mut self.restricted_spend
            };
            for at in (before_rem..after_rem).rev() {
                let k = s.player(player).remembered_mana()[at].color.index();
                if left[k] > 0 {
                    remembered::spend(s, t, player, at, paying)?;
                    left[k] -= 1;
                    self.spent[k] = self.spent[k]
                        .checked_add(L::Mana::ONE)
                        .ok_or(Full::here())?;
                }
            }
        }
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
pub(in crate::mana) fn activate_extra_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    act: &RichActivation<L::Mana>,
    price_spend: [u32; KINDS],
    made: [L::Mana; KINDS],
    restricted_made: [L::Mana; KINDS],
    paying: &Paying<L>,
) -> Result<(), Full> {
    // The marks of the mana that pays the price, which an ability may trigger on.
    let mut marks = 0;
    for (k, &n) in price_spend.iter().enumerate() {
        if n > 0 {
            let color = ManaColor::ALL[k];
            let amount = L::Mana::try_from_i64(n.into()).ok_or(Full::here())?;
            if t.mana_marks_of_payments() == 0 {
                s.spend_mana(player, color, amount);
            } else {
                marks |= remembered::spend_on_price(s, t, player, color, amount);
            }
        }
    }
    settle_unspent(s, t, sink)?;
    crate::stack::trigger::paid_from(s, t, sink, player, marks)?;
    if !s.object(slot).on_battlefield() {
        return graveyard::activate_planned(s, t, sink, player, slot, made);
    }
    let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    let permanent = tapped_source(s, slot);
    // Read while the permanent is there, which its cost may sacrifice.
    let restricted_made = act.own_restricted(restricted_made);
    let reserved = if act.total_reserved() == 0 {
        Vec::new()
    } else {
        super::super::changes::reserved_for(s, t, slot, paying)?
    };
    let ability = act.ability.map(|id| {
        s.abilities(t, slot)
            .find(|&(candidate, _)| candidate == id)
            .map(|(_, a)| a)
            .expect("activated mana ability")
    });
    if let (Some(id), Some(a)) = (act.ability, ability) {
        super::super::limits::begin_planned(s, t, (player, slot), (id, a), act.x)?;
    } else {
        super::super::limits::note_activated(s, t, slot)?;
    }
    let (card, face) = s.definition(slot).record(t);
    let follow_up = ability.filter(|a| !a.after_mana().is_empty()).map(|a| {
        let id = act.ability.expect("a printed mana ability");
        let index = match id {
            ObjectAbility::Own(i) | ObjectAbility::Merged(_, i) => i,
            ObjectAbility::Granted(_) | ObjectAbility::Lent(..) | ObjectAbility::CardGrant(_) => {
                AbilityIx::new(0)
            }
        };
        let trigger = PendingTrigger {
            of: AbilityRef {
                source: Some(permanent.into()),
                controller: player.into(),
                ability: TriggeredAbility::own(index),
                card,
                face,
            },
            ..PendingTrigger::default()
        };
        (trigger, a, s.ability_words(t, slot, id))
    });
    // The words of restricted mana, before a sacrifice moves the permanent.
    let words = match act.ability {
        Some(id) if act.restricted => s.ability_words(t, slot, id),
        _ => crate::card::Words::NONE,
    };
    let tapped = ability.is_none_or(|a| a.cost().does(crate::card::CostAction::Tap));
    let watched = resolved::begin(s, t, player, slot, tapped)?;
    let watched = watched.map(|w| if act.damage == 0 { w.with_no_more() } else { w });
    if tapped {
        event::set_tapped(s, t, sink, permanent, true)?;
        sink.note_mana_tap_payment(permanent.into(), price_spend);
    } else if ability.is_some_and(|a| a.cost().untaps()) {
        // {Q} (see CR 107.6), through the untap every other untap takes.
        event::untap(s, t, sink, permanent)?;
    }
    if act.number > 0
        && let (Some(id), Some(a)) = (act.ability, ability)
    {
        let of = (id, a);
        super::super::reveal::reveal_for_payment(s, t, sink, player, slot, of, act.number);
    }
    if act.exerts {
        crate::combat::attack_choices::mark_exerted(s, t, slot, player)?;
    }
    super::super::production::remove_cost_counter(
        s,
        t,
        sink,
        permanent.into(),
        act.removes,
        player,
    )?;
    super::super::raised::put_cost_counter(s, t, sink, permanent.into(), player, act.puts)?;
    super::super::production::pay_cost_toll(s, t, sink, player, act.toll)?;
    if act.consumed
        && let Some(ability) = ability
    {
        super::super::production::consume(s, t, sink, slot, ability)?;
    }
    let source: crate::state::ObjectRef<L> = permanent.into();
    if let Some(ability) = ability {
        crate::coverage::hit(ability);
        if act.restricted {
            for (k, &n) in restricted_made.iter().enumerate() {
                if !n.is_zero() {
                    remembered::add_amount(
                        s,
                        t,
                        sink,
                        permanent,
                        (ability, &words),
                        ManaColor::ALL[k],
                        n.to_u64(),
                    )?;
                }
            }
        }
    }
    if ability.is_none() {
        // Keep the intrinsic ability's production before its triggered additions.
        let term = act.terms()[0];
        let color = ManaColor::ALL[act.intrinsic_kind(made)];
        let added = s.add_mana(player, Some(source), color, term.amount)?;
        sink.note_from(Some(source), added);
        remembered::mark(s, t, player, Some(source), color, term.amount)?;
        let mut extra = made;
        extra[color.index()] -= term.amount;
        super::super::changes::add_extra(
            s,
            sink,
            source,
            player,
            extra.map(UnsignedNumber::to_u64),
        )?;
    } else {
        for (k, &n) in made.iter().enumerate() {
            if !n.is_zero() {
                let added = s.add_mana(player, Some(source), ManaColor::ALL[k], n)?;
                sink.note_from(Some(source), added);
            }
        }
        if t.can(Capability::MarksMana) {
            for (k, n) in act.own_made(made).into_iter().enumerate() {
                remembered::mark(s, t, player, Some(source), ManaColor::ALL[k], n)?;
            }
        }
    }
    for added in reserved {
        added.add(s, t, sink, player)?;
    }
    let produced = made.iter().chain(&restricted_made).any(|n| !n.is_zero());
    if tapped && produced && t.listens_anywhere().hears(event::EventKind::TappedForMana) {
        // What the permanent produced, without what other objects added to it.
        let own = if ability.is_none() {
            let term = act.terms()[0];
            let mut own = [L::Mana::ZERO; KINDS];
            own[term.kinds.trailing_zeros() as usize] = term.amount;
            own
        } else {
            act.own_made(made)
        };
        let kinds = (own.iter().zip(&restricted_made).enumerate())
            .filter(|(_, (a, b))| !a.is_zero() || !b.is_zero())
            .fold(0, |kinds, (k, _)| kinds | 1 << k);
        crate::stack::trigger::tapped_for_mana(s, t, source, player, kinds)?;
    }
    if let Some(watched) = watched {
        // What the ability made itself, without what other effects added to it.
        // It may make more than was planned, where its amount is counted as it resolves.
        let total = made
            .iter()
            .chain(&restricted_made)
            .fold(0_u64, |n, made| n.saturating_add(made.to_u64()));
        let kinds = (0..KINDS)
            .filter(|&k| !made[k].is_zero() || !restricted_made[k].is_zero())
            .fold(0, |kinds, k| kinds | 1 << k);
        watched.finish_with_total(s, t, sink, source, total.saturating_sub(act.added()), kinds)?;
    }
    if let Some((trigger, ability, words)) = follow_up {
        // What the ability itself made, if that was mana of one kind alone.
        let own = act.own_made(made);
        let mut kinds = (0..KINDS).filter(|&k| !own[k].is_zero() || !restricted_made[k].is_zero());
        let kind = kinds.next().filter(|_| kinds.next().is_none());
        let kind = kind.map(|k| ManaColor::ALL[k]);
        crate::interpret::after_mana(s, t, sink, trigger, ability, kind, Some(words))
    } else {
        crate::continuous::layers::refresh(s, t, sink)
    }
}
