//! Replicate, multikicker and squad additional costs (CR 702.56a, CR 702.33c, CR 702.157a):
//! how many times the
//! cost is paid, announced as an additional cost as the spell is cast (see CR 601.2b), and
//! added to the spell's total cost (see CR 601.2f).
//!
//! Implements: CR 702.56a, CR 702.33c, CR 702.33d, CR 702.157a
//!
//! [CR 702.56a](https://yawgatog.com/resources/magic-rules/#R70256a): "'Replicate [cost]'
//! means 'As an additional cost to cast this spell, you may pay [cost] any number of times'
//! and 'When you cast this spell, if a replicate cost was paid for it, copy it for each time
//! its replicate cost was paid. If the spell has any targets, you may choose new targets for
//! any of the copies.'"
//!
//! [CR 702.33c](https://yawgatog.com/resources/magic-rules/#R70233c): "'Multikicker [cost]'
//! means 'You may pay an additional [cost] any number of times as you cast this spell.' A
//! multikicker cost is a kicker cost." [CR 702.33d](https://yawgatog.com/resources/magic-rules/#R70233d):
//! "If a spell's controller declares the intention to pay any of that spell's kicker costs,
//! that spell has been 'kicked.' If a spell has two kicker costs or has multikicker, it may be
//! kicked multiple times."
//!
//! Multikicker asks the same question with [`Purpose::Multikicker`]. As the spell becomes
//! cast, a count of one or more marks the multikicker option paid, so the spell is kicked,
//! and the spell remembers the count ([`Memo::Kicked`]) for "for each time it was kicked".
//!
//! [CR 702.157a](https://yawgatog.com/resources/magic-rules/#R702157a): "“Squad [cost]” means
//! “As an additional cost to cast this spell, you may pay [cost] any number of times” and “When
//! this creature enters, if its squad cost was paid, create a token that’s a copy of it for
//! each time its squad cost was paid.”" Squad asks with [`Purpose::Squad`] and remembers the
//! count as multikicker does, which its entering trigger reads. Its option names no casting
//! kind, so a squad spell is not kicked.
//!
//! Priority offers a single cast option for a spell with replicate. Once X and any Phyrexian
//! payment are settled, casting computes the greatest number of times the replicate cost can
//! be paid on top of the spell's cost and asks [`Purpose::Replicate`] over `0..=max` when
//! `max > 0`. Where only mana for kicked spells can pay for a spell with multikicker, or only
//! the kicked spell costs little enough, 0 is no answer ([`must_kick`]). A replicate cost of counters, "Replicate—Pay {E}{E}{E}", is bounded by the
//! counters the caster has and is paid as the spell becomes cast. A game whose cards have no
//! replicate option never reaches any of this
//! ([`Capability::Replicate`]).

use vellum_card::Amount;
use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::memos::Memo;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::PlayerSet;
use crate::card::{
    CastingIx, CastingOption, Castings, CostAction, CostPart, Face, ManaCost, Prompt, Purpose,
};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Large, Layout, Queue};
use crate::mana::toll::Toll;
use crate::replacement::event::Sink;
use crate::state::{
    AbilityRef, CastStep, Casting, Count, CounterKind, ObjectRef, StackEntry, StackItem, State,
    TriggeredAbility,
};
use crate::table::{Capability, GameTable};

use super::costs::{Payability, total_cost};
use super::counters_for_less;
use super::steps::top;
use super::targets::{costs as target_costs, target_options};

/// The step after Phyrexian payment (or after X if there are no Phyrexian symbols): choosing
/// how many times to pay replicate or multikicker, where the spell has such an option in a
/// game whose cards have one, and otherwise the modes or the targets.
#[inline]
pub(super) fn after_phyrexian<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> CastStep<L> {
    if !t.can(Capability::Replicate) {
        super::given_replicate::after_printed(s, t, entry)
    } else if option_of(t, entry).is_some() {
        CastStep::Replicate {
            most: L::Count::ZERO,
        }
    } else {
        super::repeated::step(s, t, entry, 0)
    }
}

/// The replicate or multikicker option printed on `entry`'s cast face, if `entry` is a spell
/// with one.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the replicate or multikicker option printed on the face being cast"
)]
#[cold]
#[inline(never)]
fn option_of<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<CastingOption> {
    let StackItem::Spell { card, face, .. } = entry.item else {
        return None;
    };
    repeated(t.def(card).face(face)).map(|(_, option)| option)
}

/// The option printed on `face` whose cost may be paid any number of times, replicate,
/// multikicker, squad or counters removed for a lower cost, with its index among the face's options.
fn repeated(face: &Face) -> Option<(usize, CastingOption)> {
    face.casting
        .iter()
        .copied()
        .enumerate()
        .find(|(_, option)| {
            matches!(
                option,
                CastingOption::Replicate { .. }
                    | CastingOption::Multikicker(_)
                    | CastingOption::Squad(_)
                    | CastingOption::SquadCost(_)
                    | CastingOption::RemoveCountersForReduction { .. }
            )
        })
}

/// The option whose payments a cast counted: the one its caster announced a number for, or the
/// permanents sacrificed for copies ([`CastingOption::OptionalSacrificeMany`]), which are counted as
/// they are sacrificed.
fn paid(face: &Face) -> Option<(usize, CastingOption)> {
    repeated(face).or_else(|| {
        (face.casting.iter().copied().enumerate())
            .find(|(_, option)| matches!(option, CastingOption::OptionalSacrificeMany { .. }))
    })
}

/// Records the replicate, multikicker or squad option after its mana was paid so the stack
/// keeps that choice after casting (CR 702.56a), pays a replicate cost of counters as many
/// times as announced, once every other cost is paid (see CR 601.2h), and, for multikicker and
/// squad, records the number of times it was paid (CR 702.33c, CR 702.157a), which the spell
/// and the permanent it becomes remember. Adding the option sooner would also charge it as an
/// ordinary additional cost.
#[allow(
    clippy::disallowed_methods,
    reason = "looks up the paid option on the face of a completed cast"
)]
#[cold]
#[inline(never)]
pub(super) fn record_paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    times: L::Count,
) -> Result<(), Full> {
    let entry = top(s);
    let player = entry.controller();
    let (index, option) =
        paid(t.def(entry.card()).face(entry.face())).expect("a spell paid replicate");
    let spell = entry.spell().expect("a spell").slot;
    s.record_paid_option(u8::try_from(index).expect("casting option indices fit in a byte"));
    if let CastingOption::Multikicker(_) | CastingOption::Squad(_) | CastingOption::SquadCost(_) =
        option
    {
        s.remember(spell, Memo::Kicked(times))?;
    }
    if let CastingOption::Replicate {
        parts: &[CostPart::PayCounters(kind, each)],
        ..
    } = option
    {
        let count = (times.to_u64().checked_mul(u64::from(each)))
            .and_then(L::Count::try_from_u64)
            .ok_or_else(Full::here)?;
        super::parts::pay_player_counter_count(s, t, sink, player, kind, count)?;
    }
    Ok(())
}

/// The energy that paying `entry`'s replicate cost `times` times takes, none for one of mana.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the costs of the face being cast"
)]
#[cold]
#[inline(never)]
pub(super) fn energy_of<L: Layout>(t: &GameTable, entry: &StackEntry<L>, times: u64) -> Toll {
    if let StackItem::Spell { card, face, .. } = entry.item
        && let Some((_, option)) = repeated(t.def(card).face(face))
    {
        if let CastingOption::SquadCost(cost) = option {
            return super::parts::squad::toll_of(cost.parts(), times);
        }
        if let &[CostPart::PayCounters(CounterKind::Energy, each)] = option.parts() {
            let energy = u16::try_from(times.saturating_mul(each.into())).unwrap_or(u16::MAX);
            return Toll { life: 0, energy };
        }
    }
    Toll::NONE
}

/// The number of times the spell in `slot` was kicked with its multikicker cost, read before
/// it moves so that the permanent it becomes remembers it too (`replacement::event::Entry::kicked`).
#[inline]
pub(crate) fn times_kicked<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> L::Count {
    if t.can(Capability::Replicate) {
        s.times_kicked(slot)
    } else {
        L::Count::ZERO
    }
}

/// "The number of times it was kicked" of the permanent that the spell in `slot` is becoming,
/// which was cast with `paid`
/// ([CR 702.33d](https://yawgatog.com/resources/magic-rules/#R70233d)): "If a spell’s controller
/// declares the intention to pay any of that spell’s kicker costs, that spell has been
/// “kicked.”" Its multikicker or squad payments where it made any, and otherwise one for each of
/// its one or two kickers it paid (see CR 702.33b). The permanent's own memo of them is made
/// only as it arrives.
#[cold]
#[inline(never)]
pub(crate) fn entering_kicks<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    paid: vellum_card::CastingKinds,
) -> L::Count {
    kicks::<L>(s.times_kicked(slot), paid)
}

/// The number of times a spell was kicked whose multikicker cost was paid `repeated` times and that was
/// cast with `paid`, as [`entering_kicks`] counts them.
pub(crate) fn kicks<L: Layout>(repeated: L::Count, paid: vellum_card::CastingKinds) -> L::Count {
    if repeated != L::Count::ZERO {
        return repeated;
    }
    [
        vellum_card::CastingKind::Kicker,
        vellum_card::CastingKind::SecondKicker,
    ]
    .into_iter()
    .filter(|&kind| paid.contains(kind))
    .fold(repeated, |kicks, _| kicks + L::Count::from(1_u8))
}

/// Adds `replicates` copies of `face`'s replicate or multikicker cost, if it has one, to `cost` (see CR 601.2f,
/// CR 702.56a and CR 702.33c).
#[cold]
#[inline(never)]
pub(super) fn add_cost<S: SymbolCount>(
    face: &Face,
    cost: ManaCost<u64>,
    replicates: u64,
) -> Result<ManaCost<u64, S>, Full> {
    let mut cost = S::from_printed(cost);
    // Permanents sacrificed for copies are counted too, and are no mana.
    let Some((_, rep)) = repeated(face) else {
        return Ok(cost);
    };
    let rep = rep.cost();
    let add = |base: u64, each: u8| {
        u64::from(each)
            .checked_mul(replicates)
            .and_then(|scaled| base.checked_add(scaled))
            .ok_or_else(Full::here)
    };
    cost.generic = add(cost.generic, rep.generic)?;
    for (sum, each) in cost.symbols.iter_mut().zip(rep.symbols) {
        *sum = S::try_from(add((*sum).into(), each)?).map_err(|_| Full::here())?;
    }
    for (pair, _) in rep.hybrid.pairs() {
        let index = vellum_card::Hybrid::pair(pair).expect("a hybrid pair");
        let sum = add(cost.hybrid.count(index), rep.hybrid.count(index))?;
        cost.hybrid = cost
            .hybrid
            .try_with_count(index, sum)
            .ok_or_else(Full::here)?;
    }
    if rep.hybrid.has_monocolored() {
        for _ in 0..replicates {
            let (symbols, more) = cost.hybrid.monocolored().plus(rep.hybrid.monocolored());
            cost.hybrid = cost.hybrid.with_monocolored(symbols);
            cost.generic = add(cost.generic, more)?;
        }
    }
    if rep.hybrid.has_colorless_hybrid() {
        let times = u8::try_from(replicates).unwrap_or(u8::MAX);
        let counts = std::array::from_fn(|color| {
            let more = rep.hybrid.colorless_hybrid(color).saturating_mul(times);
            cost.hybrid.colorless_hybrid(color).saturating_add(more)
        });
        cost.hybrid = cost.hybrid.with_colorless_hybrid(counts);
    }
    Ok(cost)
}

/// `costs`, the options a spell of `face` is cast with, and the multikicker cost its caster has
/// announced one or more payments of, where what the spell costs may depend on whether it is
/// kicked. The stack lists that option only once it is paid ([`record_paid`]).
pub(super) fn announced(t: &GameTable, face: &Face, costs: Castings) -> Castings {
    if !t.can(Capability::PricesKicked) {
        return costs;
    }
    with_multikicker(face, costs).unwrap_or(costs)
}

/// `costs` and the multikicker option of `face`, if it has one that `costs` lacks.
pub(super) fn with_multikicker(face: &Face, costs: Castings) -> Option<Castings> {
    (face.casting.iter())
        .position(|option| matches!(option, CastingOption::Multikicker(_)))
        .and_then(|index| u8::try_from(index).ok())
        .filter(|&index| !costs.contains(CastingIx::new(index)))
        .map(|index| costs.with(index))
}

/// Settles [`CastStep::Replicate`] without asking when the player cannot afford even one
/// replicate payment: `c` then goes on to the modes or the targets.
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<(), Full> {
    let max = max_replicates(s, t, c)?;
    if max.is_zero() {
        c.step = super::given_replicate::after_printed(s, t, top(s));
    } else {
        c.step = CastStep::Replicate { most: max };
    }
    Ok(())
}

/// Whether what the caster of `entry` counts is counters removed for a lower cost
/// ([`counters_for_less`]).
fn removes_counters<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    matches!(
        option_of(t, entry),
        Some(CastingOption::RemoveCountersForReduction { .. })
    )
}

/// The greatest number of times the player can pay the replicate cost on top of the spell's
/// cost (see CR 702.56a).
pub(super) fn max_replicates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<L::Count, Full> {
    let entry = top(s);
    if removes_counters(t, entry) {
        let counts = counters_for_less::counts(s, t, c, entry)?;
        return Ok(counts.last().copied().unwrap_or(L::Count::ZERO));
    }
    let targets = target_limit(s, t, c);
    let squad = super::parts::squad::max_repetitions(s, t, entry)?;
    let limit = [counter_limit(s, t, entry), targets, squad]
        .into_iter()
        .flatten()
        .min();
    let payability = Payability::of(s, t, entry);
    let option_limit = <L::Queue<Opt<L>, OPTIONS> as Queue<_>>::CAPACITY
        .saturating_sub(1)
        .min(usize::from(u16::MAX));
    for count in 1..=option_limit as u64 + 1 {
        if limit.is_some_and(|limit| count > limit) {
            return L::Count::try_from_u64(count - 1).ok_or_else(Full::here);
        }
        let chosen = Casting {
            step: CastStep::TargetCount,
            replicates: L::Count::try_from_u64(count).ok_or_else(Full::here)?,
            ..*c
        };
        let payable = match total_cost(s, t, entry, &chosen) {
            Ok(cost) => target_costs::covers(s, t, &chosen, entry, &payability, cost)?,
            Err(full) if size_of::<L::Count>() == 1 => {
                if trial_pays_in_large(s, t, &chosen)? {
                    return Err(full);
                }
                false
            }
            Err(full) => return Err(full),
        };
        // Where the kicks say how many targets there are, those may cost more than one does.
        let payable = payable
            && (targets.is_none()
                || !target_costs::priced(t)
                || target_costs::payable_with(
                    s,
                    t,
                    &chosen,
                    entry,
                    u8::try_from(count + 1).unwrap_or(u8::MAX),
                )?);
        if !payable {
            return L::Count::try_from_u64(count - 1).ok_or_else(Full::here);
        }
    }
    // The next payment is affordable, but the decision cannot hold all the answers.
    Err(Full::here())
}

/// How often a spell with "another target for each time this spell was kicked" can be kicked:
/// once less than it has legal targets, as each is different (see CR 601.2b)
/// ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)): "The same target can't be
/// chosen multiple times for any one instance of the word “target” on the spell." `None` for
/// every other spell.
#[cold]
#[inline(never)]
fn target_limit<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Option<u64> {
    let spec = super::steps::target_spec(s, t, top(s), c.spec)?;
    if !spec.counts_kicks() {
        return None;
    }
    Some(target_options(s, t, c).count(s).saturating_sub(1))
}

/// The targets a spell of `spec` kicked `times` times chooses, where the kicks say how many, so
/// no number is asked ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c), see
/// CR 601.2b).
pub(super) fn kicked_targets(spec: &vellum_card::TargetSpec, times: u64) -> Option<u8> {
    spec.counts_kicks()
        .then(|| u8::try_from(times).map_or(u8::MAX, |times| times.saturating_add(1)))
}

/// How often the caster's counters pay `entry`'s replicate cost, if it is one of counters
/// ([CR 702.56a]): what they have, less what the other parts of this cast take of the same
/// kind, since "A player can't pay a cost without having the necessary resources to pay it
/// fully" ([CR 118.3]). A replicate cost of mana has no such bound, and one of counters has no
/// other, as its mana is nothing.
///
/// [CR 702.56a]: https://yawgatog.com/resources/magic-rules/#R70256a
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[allow(
    clippy::disallowed_methods,
    reason = "reads the costs of the face being cast"
)]
#[cold]
#[inline(never)]
fn counter_limit<L: Layout>(s: &State<L>, t: &GameTable, entry: &StackEntry<L>) -> Option<u64> {
    let StackItem::Spell {
        card, face, costs, ..
    } = entry.item
    else {
        return None;
    };
    let face = t.def(card).face(face);
    let (_, option) = repeated(face)?;
    let &[CostPart::PayCounters(kind, each)] = option.parts() else {
        return None;
    };
    // The replicate option is not among `costs` until the cast is done, so these are the
    // other payments.
    let others: u64 = (face.cost_parts(costs, t.keyed_grants()))
        .filter_map(|part| {
            if let CostPart::PayCounters(other, n) = *part
                && other == kind
            {
                Some(u64::from(n))
            } else {
                None
            }
        })
        .sum();
    let held = s.player_counters_of(entry.controller(), kind).to_u64();
    held.saturating_sub(others).checked_div(u64::from(each))
}

/// Check a cost that exceeds Small's symbol widths before deciding whether to widen.
/// The caster has chosen X and Phyrexian life, and has yet to pay for anything.
#[cold]
#[inline(never)]
fn trial_pays_in_large<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<bool, Full> {
    let wide = s.try_relayout::<Large>(t).map_err(|_| Full::here())?;
    let chosen = Casting {
        replicates: c.replicates.to_u64(),
        life_symbols: c.life_symbols,
        ..Casting::new(c.player, c.kind, CastStep::TargetCount)
    };
    let entry = top(&wide);
    let cost = total_cost(&wide, t, entry, &chosen)?;
    target_costs::covers(
        &wide,
        t,
        &chosen,
        entry,
        &Payability::of(&wide, t, entry),
        cost,
    )
}

/// The question of [`CastStep::Replicate`]: how many times to pay the replicate or
/// multikicker cost, from 0, or from 1 where the spell must be kicked ([`must_kick`]), up to
/// the greatest affordable count.
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    max: L::Count,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let option = option_of(t, entry).expect("a spell with a replicate cost");
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if let CastingOption::RemoveCountersForReduction { counter, .. } = option
        && let [CostPart::Chosen(CostAction::RemoveCounter(Some(kind)), _)] = *counter.parts()
    {
        for count in counters_for_less::counts(s, t, c, entry)? {
            out.push(Opt::Number(count))?;
        }
        let max = u16::try_from(max.to_u64()).map_err(|_| Full::here())?;
        let prompt = Prompt::remove_counters_for_reduction(kind, max);
        return Ok(Decision::options(c.player, DecisionKind::Mode, out, prompt));
    }
    let max = u16::try_from(max.to_u64()).map_err(|_| Full::here())?;
    let least = u16::from(must_kick(s, t, c, entry, option)?);
    for n in least..=max {
        out.push(Opt::Number(
            L::Count::try_from_u64(u64::from(n)).ok_or_else(Full::here)?,
        ))?;
    }
    let purpose = if matches!(option, CastingOption::Multikicker(_)) {
        Purpose::Multikicker
    } else if matches!(
        option,
        CastingOption::Squad(_) | CastingOption::SquadCost(_)
    ) {
        Purpose::Squad
    } else {
        Purpose::Replicate
    };
    let prompt = Prompt::new(purpose).cost(option.cost()).most(max);
    Ok(Decision::options(c.player, DecisionKind::Mode, out, prompt))
}

/// Whether the player casting `entry` must pay its multikicker cost at least once, where they can:
/// the only mana they have for the rest of its cost pays only for kicked spells, or the spell costs
/// more unkicked than they can pay ([CR 118.3]): "A player can't pay a cost without having the necessary
/// resources to pay it fully." The cast is offered only then too (`super::legal`).
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
fn must_kick<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    option: CastingOption,
) -> Result<bool, Full> {
    if !t.can_either(Capability::RemembersMana, Capability::PricesKicked)
        || !matches!(option, CastingOption::Multikicker(_))
    {
        return Ok(false);
    }
    let unkicked = Casting {
        step: CastStep::TargetCount,
        replicates: L::Count::ZERO,
        ..*c
    };
    let cost = total_cost(s, t, entry, &unkicked)?;
    let payability = Payability::of(s, t, entry);
    Ok(!target_costs::covers(
        s,
        t,
        &unkicked,
        entry,
        &payability,
        cost,
    )?)
}

/// Whether `of` is replicate's own cast trigger ([`vellum_card::Ability::replicate`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the ability definition of the cast trigger to identify replicate"
)]
#[cold]
#[inline(never)]
fn is_trigger<L: Layout>(t: &GameTable, of: &AbilityRef<L, TriggeredAbility>) -> bool {
    of.ability
        .of_face(t.def(of.card).face(of.face))
        .is_replicate()
}

/// Whether `of` says "choose up to X" by the modes chosen for the spell it triggers on
/// ([`Amount::ModesChosen`]).
#[cold]
#[inline(never)]
fn counts_modes<L: Layout>(t: &GameTable, of: &AbilityRef<L, TriggeredAbility>) -> bool {
    (crate::stack::trigger::ability(t, of).modes())
        .is_some_and(|modal| modal.choose.up_to == Some(&Amount::ModesChosen))
}

/// The players whose instant and sorcery spells, cast before the spell it triggers on, `of` counts:
/// its controller ([`Amount::YourInstantsAndSorceriesCastBefore`]) or everyone
/// ([`Amount::InstantsAndSorceriesCastBefore`]), those who have left the game among them. None for
/// an ability that counts no such spells.
#[cold]
#[inline(never)]
fn counts_instants_and_sorceries_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
) -> Option<PlayerSet> {
    let mut players = None;
    crate::stack::trigger::ability(t, of).walk(&mut |node| {
        if let vellum_card::Node::Amount(amount) = node {
            if *amount == Amount::YourInstantsAndSorceriesCastBefore {
                players = Some(PlayerSet::only(of.controller.seat()));
            } else if *amount == Amount::InstantsAndSorceriesCastBefore {
                players = Some(s.seated());
            }
        }
    });
    players
}

/// The count carried by a cast trigger, in a game where one of the counts can be read: the
/// times its replicate cost was paid, the modes chosen for the spell, the instant and sorcery
/// spells its controller or every player cast before it, or the spells any player did. A mode chosen several times counts each time (see [CR 700.2d]): "If a particular mode is
/// chosen multiple times, the spell is treated as if that mode appeared that many times in
/// sequence."
///
/// [CR 700.2d]: https://yawgatog.com/resources/magic-rules/#R7002d
#[cold]
#[inline(never)]
pub(crate) fn cast_amount<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of: &AbilityRef<L, TriggeredAbility>,
    spell: ObjectRef<L>,
    replicates: L::Count,
) -> Result<L::Count, Full> {
    if t.can(Capability::Replicate) && is_trigger(t, of) {
        Ok(if of.source == Some(spell) {
            replicates
        } else {
            L::Count::ZERO
        })
    } else if counts_modes(t, of) {
        Ok(L::Count::from(s.spell_modes(spell.slot).len()))
    } else if t
        .tally_place(Count::InstantsAndSorceriesCast, vellum_card::Span::ThisTurn)
        .is_some()
        && let Some(players) = counts_instants_and_sorceries_of(s, t, of)
    {
        super::steps::instants_and_sorceries_before(s, t, players, spell)
    } else {
        super::steps::cast_before(s, t)
    }
}
