//! Choosing which instructions a modal spell or ability will follow before choosing its
//! targets.
//!
//! Implements: CR 700.2a, CR 700.2b, CR 700.2c, CR 700.2d, CR 700.2i, CR 702.183a, CR 702.42a, CR 702.42b, CR 702.172a

use vellum_card::{
    CastingOption, Castings, Face, Modal, ModeIx, ModePicks, Part, Prompt, Purpose, SpecIx,
    TargetSpec,
};

use crate::bitboard::Bitboard;
use crate::decision::{Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{
    CastKind, CastStep, Casting, ObjectRef, PendingTrigger, StackEntry, StackItem, State,
    TargetPlaces, placed,
};
use crate::table::{Capability, GameTable};

use super::costs::{Payability, add_mode_costs, as_mana_pays, base_spell_cost, fit_cost};
use super::parts::escalate;
use super::steps::top;
use super::targets::costs as target_costs;
use super::targets::{Itself, distinct, paid};

mod by_x;
mod legality;
pub(super) use by_x::some_complete;
pub(super) use legality::legal_modes;

/// The step after announcing X and Phyrexian payments, if any: the modes of a modal spell
/// whose modes were not chosen yet, else its targets. A spell with X and modes chose its modes
/// before X ([`before_x`]).
#[inline]
pub(super) fn first<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> CastStep<L> {
    if t.can(Capability::ModalSpells) && definition(t, entry).is_some() && !chosen(s, entry) {
        CastStep::Modes(ModePicks::default())
    } else {
        CastStep::TargetCount
    }
}

/// The first step of a spell with an X to announce: its modes, if it is modal, and X after
/// them ([CR 601.2b]): "If the spell is modal, the player announces the mode choice (see rule
/// 700.2). ... If the spell has a variable cost that will be paid as it's being cast (such as
/// an {X} in its mana cost; see rule 107.3), the player announces the value of that
/// variable." Kozilek's Command asks its two modes, then X, then its targets.
///
/// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
#[inline]
pub(super) fn before_x<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> CastStep<L> {
    if t.can(Capability::ModalSpells) && definition(t, entry).is_some() {
        CastStep::Modes(ModePicks::default())
    } else {
        CastStep::X
    }
}

/// Whether the spell of `entry` has its modes chosen already, as one with an X does once X is
/// announced ([`before_x`]).
#[cold]
#[inline(never)]
fn chosen<L: Layout>(s: &State<L>, entry: &StackEntry<L>) -> bool {
    !s.entry_modes(entry).is_empty()
}

pub(crate) fn definition<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<&'static Modal> {
    entry.ability_in(t)?.modes()
}

/// The minimum and maximum number of modes `player` chooses for `modal` as it is cast
/// (see CR 601.2b, CR 700.2a): its printed count, as "Choose one or both —" is one
/// to two. A spell cast with its entwine cost chooses every mode without being asked
/// ([`choose_all`]).
///
/// "Choose one. If this spell was kicked, choose any number instead" is one mode, or for the
/// kicked spell from none to all of them ([`Modal::any_if_kicked`]).
///
/// A spree spell chooses one or more ([CR 702.172a]): "Spree means 'Choose one or more modes.
/// As an additional cost to cast this spell, pay the costs associated with those modes.'"
///
/// [CR 702.172a]: https://yawgatog.com/resources/magic-rules/#R702172a
#[cold]
#[inline(never)]
pub(super) fn mode_bounds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    player: crate::ids::Seat,
    itself: Itself<L>,
) -> (u8, u8) {
    if modal.spree {
        return (1, every_mode(modal));
    }
    if modal.choose.up_to.is_some() && modal.extra.is_none() {
        return (0, most_up_to(s, t, modal));
    }
    let printed = (modal.choose.min, modal.choose.max);
    let Some(extra) = modal.extra else {
        return printed;
    };
    let holds = if let Some(slot) = itself.spell {
        // What the spell being cast pays is on its stack entry, which no ability reads yet.
        if let vellum_card::Condition::Paid(kind) = extra.condition {
            paid::kinds(s, t, itself).contains(kind)
        } else {
            crate::interpret::holds_for(s, t, slot, player, &extra.condition)
        }
    } else {
        // "When you cast this spell, choose one. If it was kicked, choose both instead."
        choosing_trigger(s)
            .is_some_and(|trigger| crate::interpret::holds(s, t, &trigger, &extra.condition))
    };
    if holds {
        // "Choose any number instead": none too (see CR 700.2a).
        let min = if modal.any_number_if_kicked() {
            0
        } else if extra.optional {
            modal.choose.min
        } else {
            extra.max
        };
        (min, extra.max)
    } else {
        printed
    }
}

/// The triggered ability on top of the stack, whose modes are being chosen, as the interpreter
/// reads a trigger. It remembers the spell it triggered on, so what was paid for that spell is
/// known even once the spell has left the stack. None for a spell or an activated ability.
#[cold]
#[inline(never)]
pub(super) fn choosing_trigger<L: Layout>(s: &State<L>) -> Option<PendingTrigger<L>> {
    let entry = top(s);
    let StackItem::Triggered { of, info } = entry.item else {
        return None;
    };
    Some(PendingTrigger {
        of,
        info,
        words: Some(entry.words),
        batch: entry.batch,
    })
}

/// The most modes the spell or triggered ability on top of the stack may choose where it says
/// "choose up to" a number or an amount ([`vellum_card::ModeCount::up_to`]): the amount, read of the ability as its
/// modes are chosen, and never more than it has modes, since none is chosen twice (see
/// CR 700.2d).
#[cold]
#[inline(never)]
fn most_up_to<L: Layout>(s: &State<L>, t: &GameTable, modal: &Modal) -> u8 {
    if let Some(number) = modal.choose.up_to_number() {
        return number;
    }
    let (Some(&amount), Some(trigger)) = (modal.choose.up_to, choosing_trigger(s)) else {
        return modal.choose.max;
    };
    let most = crate::interpret::amount_of_trigger(s, t, &trigger, amount);
    // An amount too large to read is more than the ability has modes.
    most.map_or(modal.choose.max, |most| {
        u8::try_from(most).map_or(modal.choose.max, |most| most.min(modal.choose.max))
    })
}

/// The modes of `modal`, the triggered or activated ability of `entry`, that its source remembers were
/// chosen before and can't be again: none unless it says "that hasn't been chosen"
/// ([`vellum_card::ModeCount::ONE_UNCHOSEN`]).
#[inline]
fn chosen_before<L: Layout>(s: &State<L>, entry: &StackEntry<L>, modal: &Modal) -> u8 {
    match &entry.item {
        StackItem::Triggered { of, .. } if modal.choose.unchosen => {
            s.modes_chosen_before(of, modal.choose.this_turn)
        }
        StackItem::Activated { of, .. } if modal.choose.unchosen => {
            s.modes_chosen_before(of, modal.choose.this_turn)
        }
        StackItem::Triggered { .. } | StackItem::Spell { .. } | StackItem::Activated { .. } => 0,
    }
}

/// Begins choosing the modes of `modal`, the triggered ability just put on the stack
/// ([CR 700.2b]): "The controller of a modal triggered ability chooses the mode(s) as part of putting
/// that ability on the stack." `None` where no mode can be chosen, because each is illegal or
/// was chosen before or because the ability may choose up to none (see [CR 603.3c]): "If no mode is
/// chosen, the ability is removed from the stack."
///
/// [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b
/// [CR 603.3c]: https://yawgatog.com/resources/magic-rules/#R6033c
#[cold]
#[inline(never)]
pub(super) fn of_trigger<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    modal: &Modal,
) -> Result<Option<CastStep<L>>, Full> {
    let entry = top(s);
    let (itself, player) = (Itself::top(entry), entry.controller());
    let x = vellum_kernel::UnsignedNumber::to_u64(entry.x);
    let legal = legal_modes(s, t, modal, player, itself, x, entry.source())
        & !chosen_before(s, entry, modal);
    let legal = if modal.choose.distinct_targets {
        distinct::offers(
            s,
            t,
            modal,
            ModePicks::default(),
            legal,
            player,
            itself,
            x,
            entry.source(),
        )
    } else {
        legal
    };
    let (min, max) = mode_bounds(s, t, modal, player, itself);
    if max == 0 || legal.count_ones() < u32::from(min.max(1)) {
        return Ok(None);
    }
    if super::random_mode::applies(s, t, modal) {
        let picks = super::random_mode::pick(s, t, sink, player, legal)?;
        return finish(s, t, picks, false).map(Some);
    }
    // "Choose both instead" leaves nothing to ask: each mode is legal and must be chosen.
    if modal.extra.is_some() && !modal.repeat && min == every_mode(modal) {
        return choose_all(s, t, false).map(Some);
    }
    Ok(Some(CastStep::Modes(ModePicks::default())))
}

/// Whether a player can announce a complete set of legal modes (see CR 601.2b). A spell with a
/// budget of pawprints can be cast with no mode, so with none legal too (see CR 700.2i), and so can
/// one that says "choose up to" a number.
#[cold]
#[inline(never)]
pub(super) fn can_choose<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    modal: &Modal,
    player: crate::ids::Seat,
    itself: Itself<L>,
    x: u64,
    source: Option<ObjectRef<L>>,
) -> bool {
    if modal.choose.budget != 0 {
        return true;
    }
    let (min_choose, _) = mode_bounds(s, t, modal, player, itself);
    let legal = legal_modes(s, t, modal, player, itself, x, source).count_ones();
    if modal.repeat {
        legal > 0 || min_choose == 0
    } else {
        legal >= u32::from(min_choose)
    }
}

/// Whether `costs` pays `face`'s entwine cost ([`CastingOption::Entwine`]).
pub(super) fn entwines(face: &Face, costs: Castings) -> bool {
    !costs.is_empty()
        && costs
            .listed(face)
            .any(|option| matches!(option, CastingOption::Entwine { .. }))
}

/// The number of modes of `modal`, as many as a spell can choose.
pub(super) fn every_mode(modal: &Modal) -> u8 {
    u8::try_from(modal.modes.len())
        .unwrap_or(u8::MAX)
        .min(ModePicks::MAX_PICKS)
}

/// Whether the spell being cast, `entry`, had its entwine cost chosen.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the casting options printed on the face being cast"
)]
#[cold]
#[inline(never)]
pub(super) fn entwined<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    match entry.item {
        StackItem::Spell {
            card, face, costs, ..
        } => entwines(t.def(card).face(face), costs),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => false,
    }
}

/// Whether casting `face` with `costs` is refused because its entwine cost is chosen and not
/// every mode is legal: an entwined spell chooses them all (see CR 700.2a and CR 702.42a).
#[cold]
#[inline(never)]
pub(super) fn entwine_refused<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    face: &Face,
    costs: Castings,
    player: crate::ids::Seat,
    itself: Itself<L>,
) -> bool {
    entwines(face, costs)
        && face
            .spell_ability_with(costs)
            .and_then(vellum_card::Ability::modes)
            .is_some_and(|modal| {
                let every = u8::MAX >> (8 - modal.modes.len().min(8));
                legal_modes(s, t, modal, player, itself, 0, None) != every
            })
}

/// CR 702.183a: "Choose one. As an additional cost to cast this spell, pay the cost
/// associated with that mode." For spells with multiple costed picks, each offer leaves
/// a complete, payable selection. The search visits combinations in printed order.
#[cold]
#[inline(never)]
pub(super) fn payable_modes(
    modal: &Modal,
    picks: ModePicks,
    legal: u8,
    bounds: (u8, u8),
    mut pays: impl FnMut(ModePicks) -> Result<bool, Full>,
) -> Result<u8, Full> {
    let available = unpicked(modal, picks, legal);
    let mut offered = 0;
    for (index, _) in (0u8..).zip(modal.modes) {
        if available & (1 << index) == 0 {
            continue;
        }
        let next = picks.with(ModeIx::new(index));
        if can_finish(
            modal,
            next,
            unpicked(modal, next, available),
            bounds,
            &mut pays,
        )? {
            offered |= 1 << index;
        }
    }
    Ok(offered)
}

/// The modes of `legal` that may be picked after `picks`: any again where the spell may repeat
/// a mode, else those not picked yet. Where the modes are chosen within a budget of pawprints,
/// those it still pays for ([CR 700.2i]): "While casting such a spell, its controller can choose
/// any number of modes such that the total number of pawprint symbols listed for the chosen
/// modes is not greater than the specified number."
///
/// [CR 700.2i]: https://yawgatog.com/resources/magic-rules/#R7002i
fn unpicked(modal: &Modal, picks: ModePicks, legal: u8) -> u8 {
    if modal.choose.budget != 0 {
        modal.within_budget(picks, legal)
    } else if modal.repeat {
        legal
    } else {
        picks
            .iter()
            .fold(legal, |mask, pick| mask & !(1 << pick.get()))
    }
}

/// The most modes [`can_finish`] tries for a spell that chooses from `min` to `max`: `min`, unless
/// some target may lower its cost, when a mode more may make it payable.
pub(super) fn most_tried(t: &GameTable, min: u8, max: u8) -> u8 {
    if target_costs::may_lower(t) { max } else { min }
}

/// Whether `pays` accepts `picks` with modes of `legal` after them, at least `min` in all and no
/// more than `max` once `min` are chosen.
pub(super) fn can_finish(
    modal: &Modal,
    picks: ModePicks,
    mut legal: u8,
    (min, max): (u8, u8),
    pays: &mut impl FnMut(ModePicks) -> Result<bool, Full>,
) -> Result<bool, Full> {
    if picks.len() >= min {
        if pays(picks)? {
            return Ok(true);
        }
        if picks.len() >= max {
            return Ok(false);
        }
        legal = modal.within_budget(picks, legal);
    }
    while legal != 0 {
        let index = u8::try_from(legal.trailing_zeros()).expect("the index of a bit in a byte");
        let next = legal & !(1 << index);
        let remaining = if modal.repeat { legal } else { next };
        let picked = picks.with(ModeIx::new(index));
        if can_finish(modal, picked, remaining, (min, max), pays)? {
            return Ok(true);
        }
        legal = next;
    }
    Ok(false)
}

/// Checks the additional costs of the modes offered on the stack. A free cast replaces
/// only the printed mana cost (see CR 118.9d): "any additional costs, cost increases,
/// and cost reductions that affect that spell are applied to that alternative cost." With them
/// comes the most modes a caster can pay for in all, where each beyond the first costs
/// escalate's cost.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of the spell being cast"
)]
fn payable_on_stack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    modal: &Modal,
    picks: ModePicks,
    legal: u8,
    bounds: (u8, u8),
) -> Result<Payable, Full> {
    use vellum_kernel::UnsignedNumber as _;
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = entry.item
    else {
        unreachable!("a modal spell");
    };
    let face = t.def(card).face(face);
    let mut payability = Payability::of(s, t, entry);
    let x = entry.x.to_u64();
    let base = base_spell_cost(
        s,
        t,
        c.player,
        object.slot,
        face,
        costs,
        x,
        s.cost_increase(object),
        c.free(),
    );
    let base = super::given_replicate::add_cost(s, t, object.slot, face, x, base)?;
    // The total with the modes `picks`, by its symbols and as mana pays it, once targets not
    // chosen yet add `raise` generic mana, or take it away where it is negative: before any
    // minimum (see CR 601.2f).
    let total = |picks, raise: i64| {
        let mut cost = add_mode_costs(base, modal, picks);
        cost.generic = (cost.generic).saturating_add(u64::try_from(raise).unwrap_or(0));
        let less = if raise < 0 { raise.unsigned_abs() } else { 0 };
        let cost = crate::continuous::rule_change::reduced_spell_cost(
            s,
            t,
            c.player,
            object.slot,
            face,
            costs,
            x,
            cost,
            &crate::continuous::rule_change::Less::generic(less),
        )?;
        let symbols = fit_cost::<L>(cost)?;
        Ok::<_, Full>((symbols, as_mana_pays(s, t, object, c, symbols)?))
    };
    let by_part = escalate::escalates(t, entry);
    let mut pays = |picks| {
        // Escalate paid with objects: they must be there beside the mana with these modes.
        let after;
        let s = if by_part {
            let Some(chosen) = escalate::with_modes(s, t, picks)? else {
                return Ok(false);
            };
            after = chosen;
            &after
        } else {
            s
        };
        let (symbols, cost) = total(picks, 0)?;
        payability.trying(symbols);
        if !target_costs::priced(t) {
            return payability.covers(s, t, c, entry, cost);
        }
        target_costs::modes_payable(
            s,
            t,
            modal,
            picks,
            face,
            c.player,
            Itself::top(entry),
            x,
            &mut |raise| {
                let c = &Casting {
                    target_life: raise.life,
                    ..*c
                };
                let (symbols, cost) = total(picks, raise.mana)?;
                payability.trying(symbols);
                payability.covers(s, t, c, entry, cost)
            },
        )
    };
    let modes = payable_modes(modal, picks, legal, bounds, &mut pays)?;
    let most = if modal.escalates() || by_part {
        most_escalated(modal, picks, modes, bounds, &mut pays)?
    } else {
        u8::MAX
    };
    // Where no target lowers the cost, the modes picked were payable when they were offered.
    let done = picks.len() < bounds.0 || bounds.0 >= bounds.1 || pays(picks)?;
    Ok(Payable { modes, most, done })
}

/// What the caster of a modal spell can pay for once some modes are picked.
struct Payable {
    /// The modes that may be picked next, a bit for each.
    modes: u8,
    /// The most modes in all.
    most: u8,
    /// Whether the spell may be cast with the modes picked and no other.
    done: bool,
}

/// The most modes that can be chosen with `picks` among them and the rest among `offered`, as
/// far as the caster can pay escalate's cost for each beyond the first
/// (see CR 702.120a). Every mode adds the same cost for escalate, but the targets of one may cost
/// more than those of another, so a mode that is too dear is passed over for the next.
#[cold]
#[inline(never)]
fn most_escalated(
    modal: &Modal,
    picks: ModePicks,
    offered: u8,
    (min, max): (u8, u8),
    pays: &mut impl FnMut(ModePicks) -> Result<bool, Full>,
) -> Result<u8, Full> {
    if max > min {
        // Another mode's target may lower the cost by more than escalate raises it.
        for n in (picks.len() + 1..=max).rev() {
            let left = unpicked(modal, picks, offered);
            if can_finish(modal, picks, left, (n, n), pays)? {
                return Ok(n);
            }
        }
        return Ok(picks.len());
    }
    let mut picks = picks;
    let mut left = unpicked(modal, picks, offered);
    while left != 0 {
        let index = u8::try_from(left.trailing_zeros()).expect("the index of a bit in a byte");
        let more = picks.with(ModeIx::new(index));
        if pays(more)? {
            picks = more;
            left = unpicked(modal, picks, left);
        } else {
            left &= !(1 << index);
        }
    }
    Ok(picks.len())
}

#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    picks: ModePicks,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let modal = definition(t, entry).expect("a modal spell");
    let itself = Itself::top(entry);
    let (min_choose, max_choose) = mode_bounds(s, t, modal, c.player, itself);
    let mut list = L::Queue::default();
    let mut done = picks.len() >= min_choose && picks.len() < max_choose
        || modal.choose.or_none && picks.is_empty();
    // A spree spell, or one that chooses "one or both" or "one or more", offers "Done" first
    // once it has its fewest modes, so a policy that takes the first answer casts it with its
    // first legal mode only. A spell that may choose more on a condition offers it last, and so
    // does an ability that chooses "up to" a number, whose modes cost nothing more, and a spell
    // that may choose no mode (pawprints, "up to" with repeats), else cast with none.
    let done_first = modal.spree
        || (modal.choose.is_range() && modal.choose.up_to.is_none() && modal.choose.min > 0);
    let legal = legal_modes(
        s,
        t,
        modal,
        c.player,
        itself,
        vellum_kernel::UnsignedNumber::to_u64(entry.x),
        entry.source(),
    ) & !chosen_before(s, entry, modal);
    let legal = if modal.choose.distinct_targets {
        let x = vellum_kernel::UnsignedNumber::to_u64(entry.x);
        distinct::offers(
            s,
            t,
            modal,
            picks,
            legal,
            c.player,
            itself,
            x,
            entry.source(),
        )
    } else {
        legal
    };
    let by_part = t.can(Capability::CostedModes) && escalate::escalates(t, entry);
    let costed = t.can(Capability::CostedModes) && modal.has_mode_costs() || by_part;
    let bounds = (min_choose, most_tried(t, min_choose, max_choose));
    let (legal, affordable) = if costed {
        let payable = payable_on_stack(s, t, c, entry, modal, picks, legal, bounds)?;
        done &= payable.done || payable.modes == 0;
        (payable.modes, payable.most)
    } else if let Some(offered) = by_x::offered(s, t, c, entry, modal, picks, bounds)? {
        done = done && (offered == 0 || by_x::some_x(s, t, c, picks)?);
        (offered, u8::MAX)
    } else if target_costs::priced(t) && entry.spell().is_some() {
        // Each mode offered leaves targets the caster can pay for.
        let pays = |picks| target_costs::leaves_priced_targets(s, t, c, entry, Some(picks));
        let offered = payable_modes(modal, picks, legal, bounds, pays)?;
        // More modes may lower the cost where these alone can't be paid for.
        if done && offered != 0 && target_costs::may_lower(t) {
            done = pays(picks)?;
        }
        (offered, u8::MAX)
    } else if c.kind == CastKind::Activation && crate::continuous::ability_cost::any_aimed(t) {
        // Each mode offered has targets with which the caster can pay the cost they change.
        let pays =
            |picks| super::targets::aimed::picked_modes_payable(s, t, c, entry, modal, picks);
        (payable_modes(modal, picks, legal, bounds, pays)?, u8::MAX)
    } else {
        (unpicked(modal, picks, legal), u8::MAX)
    };
    let max_choose = max_choose.min(affordable);
    if done && done_first {
        list.push(Opt::Pass)?;
    }
    for (index, _) in (0u8..).zip(modal.modes) {
        if legal & (1 << index) != 0 {
            list.push(Opt::Number(L::Count::from(index)))?;
        }
    }
    if done && !done_first {
        list.push(Opt::Pass)?;
    }
    let prompt = Prompt::new(Purpose::Modes)
        // The modes of a spell with escalate have no costs of their own, so they are asked for as
        // those of any "one or more" are.
        .part(if costed && !modal.escalates() && !by_part {
            Part::CostedMode
        } else {
            Part::Pick
        })
        .count(u16::from(max_choose))
        .most(u16::from(max_choose - picks.len()));
    // A spell's object, or the source of an activated ability (see CR 700.2a).
    let about = entry
        .spell()
        .map(|spell| spell.slot)
        .or_else(|| entry.source().map(|source| source.slot))
        .map_or(Bitboard::EMPTY, Bitboard::single);
    Ok(Decision::options(c.player, DecisionKind::Mode, list, prompt).about(about))
}

/// Applies one answer (`Opt::Number` or `Opt::Pass`) to a modal spell's mode prompt.
#[cold]
#[inline(never)]
pub(super) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &Casting<L>,
    picks: ModePicks,
    option: Option<Opt<L>>,
    x: bool,
) -> Result<CastStep<L>, Full> {
    match option {
        Some(Opt::Pass) => finish(s, t, picks, x),
        Some(Opt::Number(n)) => pick(
            s,
            t,
            c,
            picks,
            ModeIx::new(vellum_kernel::UnsignedNumber::to_u8_saturating(n)),
            x,
        ),
        _ => unreachable!("mode"),
    }
}

#[cold]
#[inline(never)]
fn pick<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &Casting<L>,
    picks: ModePicks,
    mode: ModeIx,
    x: bool,
) -> Result<CastStep<L>, Full> {
    let entry = top(s);
    let modal = definition(t, entry).expect("a modal spell");
    let itself = Itself::top(entry);
    let (min_choose, max_choose) = mode_bounds(s, t, modal, c.player, itself);
    let picks = picks.with(mode);
    if picks.len() < min_choose {
        return Ok(CastStep::Modes(picks));
    }
    if picks.len() < max_choose {
        let legal = legal_modes(
            s,
            t,
            modal,
            c.player,
            itself,
            vellum_kernel::UnsignedNumber::to_u64(entry.x),
            entry.source(),
        ) & !chosen_before(s, entry, modal);
        let legal = if modal.choose.distinct_targets {
            let x = vellum_kernel::UnsignedNumber::to_u64(entry.x);
            distinct::offers(
                s,
                t,
                modal,
                picks,
                legal,
                c.player,
                itself,
                x,
                entry.source(),
            )
        } else {
            legal
        };
        let available = if t.can(Capability::CostedModes)
            && (modal.has_mode_costs() || escalate::escalates(t, entry))
        {
            let bounds = (min_choose, most_tried(t, min_choose, max_choose));
            payable_on_stack(s, t, c, entry, modal, picks, legal, bounds)?.modes
        } else if let Some(offered) =
            by_x::offered(s, t, c, entry, modal, picks, (min_choose, max_choose))?
        {
            offered
        } else {
            unpicked(modal, picks, legal)
        };
        if available != 0 {
            return Ok(CastStep::Modes(picks));
        }
    }
    finish(s, t, picks, x)
}

/// Chooses every mode of the spell being cast, whose entwine cost was chosen, without asking
/// ([CR 702.42a]): "'Entwine [cost]' means 'You may choose all modes of this spell instead of
/// just the number specified. If you do, you pay an additional [cost].'" The modes are kept in
/// printed order ([`ModePicks::with`]), so the spell follows them as [CR 702.42b] says: "If the
/// entwine cost was paid, follow the text of each of the modes in the order written on the
/// card when the spell resolves."
///
/// [CR 702.42a]: https://yawgatog.com/resources/magic-rules/#R70242a
/// [CR 702.42b]: https://yawgatog.com/resources/magic-rules/#R70242b
#[cold]
#[inline(never)]
pub(super) fn choose_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: bool,
) -> Result<CastStep<L>, Full> {
    let modal = definition(t, top(s)).expect("a modal spell");
    let picks = (0..every_mode(modal)).fold(ModePicks::default(), |picks, index| {
        picks.with(ModeIx::new(index))
    });
    finish(s, t, picks, x)
}

/// Locks in the chosen modes, which a source whose ability chooses only among those that
/// haven't been chosen remembers, and advances to X or targets (see CR 601.2b).
#[cold]
#[inline(never)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    picks: ModePicks,
    x: bool,
) -> Result<CastStep<L>, Full> {
    s.choose_modes(picks)?;
    super::dilemma::face(s, t, picks)?;
    // An ability that is countered was activated all the same, and its mode was chosen.
    if let Some(modal) = definition(t, top(s)).filter(|modal| modal.choose.unchosen) {
        match top(s).item {
            StackItem::Triggered { of, .. } => {
                s.remember_modes_chosen(&of, picks, modal.choose.this_turn)?;
            }
            StackItem::Activated { of, .. } => {
                s.remember_modes_chosen(&of, picks, modal.choose.this_turn)?;
            }
            StackItem::Spell { .. } => {}
        }
    }
    // A spell with an X to announce announces it after its modes (see CR 601.2b).
    Ok(if x {
        CastStep::X
    } else {
        CastStep::TargetCount
    })
}

/// CR 700.2c: "its controller will need to choose those targets only if they chose
/// that mode." CR 700.2d: "If that mode requires a target, the same player or object may
/// be chosen as the target for each of those modes, or different targets may be chosen."
#[cold]
#[inline(never)]
pub(super) fn target<L: Layout>(
    s: &State<L>,
    modal: &Modal,
    entry: &StackEntry<L>,
    spec: SpecIx,
) -> Option<&'static TargetSpec> {
    let picks = s.entry_modes(entry);
    let (mode, spec) = modal.target(picks, spec)?;
    mode.targets.get(spec.index())
}

/// The legal targets across all chosen modes (see CR 608.2b).
#[cold]
#[inline(never)]
pub(crate) fn legal_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    modal: &vellum_card::Modal,
) -> TargetPlaces<L> {
    let picks = s.entry_modes(entry);
    let mut legal = TargetPlaces::default();
    for (place, target) in placed(entry.targets.as_slice()) {
        let still = match modal.target(picks, target.spec()) {
            Some((mode, spec)) => {
                super::still_legal_for_spec(s, t, entry, &mode.targets[spec.index()], target)
            }
            // A target of a card spliced onto the spell (see CR 702.47d).
            None => super::splice::still_legal(s, t, entry, target),
        };
        if still {
            legal.insert(place);
        }
    }
    legal
}
