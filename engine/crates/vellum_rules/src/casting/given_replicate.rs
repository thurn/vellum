//! Replicate granted to spells by rule changes ([`Governed::GrantReplicate`]): "Each instant and
//! sorcery spell you cast has replicate. The replicate cost is equal to its mana cost."
//!
//! Implements: none. Extends replicate and cast triggers for rule-granted replicate.
//!
//! A spell with no mana cost cannot be replicated. Each granted instance is paid separately and
//! queues its own copy trigger when the spell becomes cast (see CR 702.56b), using
//! [`Memo::GrantedReplicate`]. The copies are made even if the granting permanent leaves before the
//! trigger resolves, but not if it left as the spell was paid for.

pub(super) mod life;

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_card::{Face, FaceIx, Governed, ManaCost, Prompt, Purpose, Words};
use vellum_kernel::memos::Memo;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::continuous::rule_change;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::{self, Evaluate as _};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::stack::trigger;
use crate::state::{
    AbilityRef, CastStep, Casting, ObjectRef, PendingTrigger, RuleId, RuleKind, Rules, StackEntry,
    StackItem, State, TriggerInfo, TriggeredAbility,
};
use crate::table::GameTable;

use super::extra_payments;
use super::steps::top;

/// The step after any printed replicate: paying granted replicate instances when a
/// [`RuleKind::GrantReplicate`] rule applies to a spell with a mana cost, and otherwise
/// [`super::pay_more_for_counters::after_granted_replicate`].
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads whether the face being cast has a mana cost"
)]
pub(super) fn after_printed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> CastStep<L> {
    if t.rules_of(RuleKind::GrantReplicate).is_empty() {
        return super::pay_more_for_counters::after_granted_replicate(s, t, entry);
    }
    let StackItem::Spell {
        object,
        controller,
        card,
        face,
        ..
    } = entry.item
    else {
        return super::pay_more_for_counters::after_granted_replicate(s, t, entry);
    };
    if !t.def(card).face(face).has_mana_cost {
        return super::pay_more_for_counters::after_granted_replicate(s, t, entry);
    }
    let count = instances(s, t, controller, object.slot);
    if count > 0 {
        CastStep::GrantedReplicate {
            most: L::Count::ZERO,
            left: u8::try_from(count - 1).unwrap_or(u8::MAX),
        }
    } else {
        super::pay_more_for_counters::after_granted_replicate(s, t, entry)
    }
}

/// How many [`RuleKind::GrantReplicate`] rule instances apply to the spell in `slot` cast by
/// `player` (one for each permanent or emblem maker, plus any resolved effect).
pub(super) fn instances<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> usize {
    let in_force = (s.rules_for(player)).common(t.rules_of(RuleKind::GrantReplicate));
    if in_force.is_empty() {
        return 0;
    }
    let accepts = |&id: &RuleId| {
        let Governed::GrantReplicate(spells) = t.rule(id).what else {
            unreachable!("a rule of kind GrantReplicate");
        };
        spells.matches(s, t, slot, player, &Words::NONE)
    };
    let mut made = 0;
    let mut unmade = in_force;
    rule_change::each_maker(s, t, RuleKind::GrantReplicate, &mut |_, id, controller| {
        if filter::is_for(&t.rule(id).players, player, controller) && accepts(&id) {
            made += 1;
            unmade = unmade.without(Rules::NONE.with(id));
        }
    });
    made + unmade.iter().filter(accepts).count()
}

/// The replicate cost equal to `face`'s mana cost with `x` substituted for any `{X}` symbols.
pub(super) fn replicate_cost(face: &Face, x: u64) -> ManaCost<u64> {
    let mut rep = face.cost.map_generic(u64::from);
    if rep.x > 0 {
        rep.generic = rep
            .generic
            .saturating_add(u64::from(rep.x).saturating_mul(x));
        rep.x = 0;
    }
    rep
}

/// Adds `times` copies of `face`'s mana cost (with `x` substituted) to `cost`, less the `life`
/// Phyrexian symbols of them that are paid with life ([`life`]).
#[cold]
#[inline(never)]
pub(super) fn add_mana_cost<S: SymbolCount>(
    face: &Face,
    x: u64,
    mut cost: ManaCost<u64, S>,
    times: u64,
    life: u8,
) -> Result<ManaCost<u64, S>, Full> {
    let rep = replicate_cost(face, x);
    if times == 0 {
        return Ok(cost);
    }
    let less = |by_life: bool| if by_life { u64::from(life) } else { 0 };
    let add = |base: u64, each: u8, less: u64| {
        u64::from(each)
            .checked_mul(times)
            .map(|scaled| scaled.saturating_sub(less))
            .and_then(|scaled| base.checked_add(scaled))
            .ok_or_else(Full::here)
    };
    cost.generic = rep
        .generic
        .checked_mul(times)
        .and_then(|scaled| cost.generic.checked_add(scaled))
        .ok_or_else(Full::here)?;
    let color = rep.phyrexian_color();
    for (at, (sum, each)) in cost.symbols.iter_mut().zip(rep.symbols).enumerate() {
        let sum_with = add((*sum).into(), each, less(color == Some(at)))?;
        *sum = S::try_from(sum_with).map_err(|_| Full::here())?;
    }
    let phyrexian_pair = rep.hybrid.phyrexian_pair().map(usize::from);
    for (pair, _) in rep.hybrid.pairs() {
        let index = vellum_card::Hybrid::pair(pair).expect("a hybrid pair");
        let less = less(phyrexian_pair == Some(index));
        let sum = add(cost.hybrid.count(index), rep.hybrid.count(index), less)?;
        cost.hybrid = cost
            .hybrid
            .try_with_count(index, sum)
            .ok_or_else(Full::here)?;
    }
    if rep.hybrid.has_monocolored() {
        for _ in 0..times {
            let (symbols, more) = cost.hybrid.monocolored().plus(rep.hybrid.monocolored());
            cost.hybrid = cost.hybrid.with_monocolored(symbols);
            cost.generic = cost
                .generic
                .checked_add(u64::from(more))
                .ok_or_else(Full::here)?;
        }
    }
    Ok(cost)
}

/// Adds the granted replicate costs already remembered on `spell` to `cost`.
#[inline]
pub(super) fn add_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: L::Slot,
    face: &Face,
    x: u64,
    cost: ManaCost<u64>,
) -> Result<ManaCost<u64>, Full> {
    if t.rules_of(RuleKind::GrantReplicate).is_empty() {
        return Ok(cost);
    }
    let total = s.granted_replicate_total(spell);
    if total == 0 {
        return Ok(cost);
    }
    add_mana_cost::<u8>(face, x, cost, total, s.granted_replicate_life(spell))
}

/// Settles [`CastStep::GrantedReplicate`] without asking when the player cannot afford even one
/// granted replicate payment.
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    left: u8,
) -> Result<(), Full> {
    let max = extra_payments::most(
        s,
        t,
        c,
        life::symbols_each(s, t, c),
        State::add_granted_replicate,
    )?;
    if max.is_zero() {
        c.step = super::pay_more_for_counters::after_granted_replicate(s, t, top(s));
    } else {
        c.step = CastStep::GrantedReplicate { most: max, left };
    }
    Ok(())
}

/// Builds the number decision for [`CastStep::GrantedReplicate`].
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana cost of the face being cast"
)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    most: L::Count,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let StackItem::Spell { card, face, .. } = entry.item else {
        unreachable!("a spell being cast");
    };
    let cast_face = t.def(card).face(face);
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let max = u16::try_from(most.to_u64()).map_err(|_| Full::here())?;
    for n in 0..=max {
        out.push(Opt::Number(
            L::Count::try_from_u64(u64::from(n)).ok_or_else(Full::here)?,
        ))?;
    }
    let prompt = Prompt::new(Purpose::Replicate)
        .cost(cast_face.cost)
        .most(max);
    Ok(Decision::options(c.player, DecisionKind::Mode, out, prompt))
}

/// Records the player's answer to [`CastStep::GrantedReplicate`] and advances to the next
/// instance, or after the last to the question of how much of them life pays ([`life`]) and then to
/// [`super::pay_more_for_counters::after_granted_replicate`].
#[cold]
#[inline(never)]
pub(super) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    n: L::Count,
    left: u8,
) -> Result<(), Full> {
    if !n.is_zero()
        && let Some(spell) = top(s).spell()
    {
        s.remember(spell.slot, Memo::GrantedReplicate(n))?;
    }
    if left > 0 {
        settle(s, t, c, left - 1)?;
        if matches!(c.step, CastStep::GrantedReplicate { .. }) {
            return Ok(());
        }
    } else {
        c.step = super::pay_more_for_counters::after_granted_replicate(s, t, top(s));
    }
    life::settle(s, t, c)
}

/// Enqueues one separate replicate copy trigger for each granted replicate instance that was paid
/// (see CR 702.56b) and that the spell still has as it becomes cast (see CR 601.2i): the permanent
/// that gave it may have been sacrificed for the spell. The instances are equal, so it does not
/// matter which of them are left.
#[cold]
#[inline(never)]
pub(super) fn trigger_on_cast<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    object: ObjectRef<L>,
    controller: Seat,
    card: L::Card,
    face: FaceIx,
) -> Result<(), Full> {
    let mut counts: L::Queue<L::Count, 16> = Default::default();
    for count in s.granted_replicates(object.slot) {
        counts.push(count)?;
    }
    if counts.as_slice().is_empty() {
        return Ok(());
    }
    crate::continuous::layers::refresh(s, t, sink)?;
    let given = instances(s, t, controller, object.slot);
    for &amount in counts.as_slice().iter().take(given) {
        let pending = PendingTrigger {
            of: AbilityRef {
                source: Some(object),
                card,
                face,
                ability: TriggeredAbility::given_replicate(),
                controller: controller.into(),
            },
            info: TriggerInfo::new(Some(object), controller, amount).with_replicate_paid(),
            words: None,
            batch: Default::default(),
        };
        trigger::enqueue(s, t, pending)?;
    }
    Ok(())
}
