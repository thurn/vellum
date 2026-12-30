//! Replicate granted to spells by rule changes: "Each instant and sorcery spell you cast has
//! replicate. The replicate cost is equal to its mana cost." ([`Governed::GrantReplicate`]) and
//! "Artifact spells you cast have replicate {2}{U}." ([`Governed::GrantReplicateCost`]).
//!
//! Implements: none. Extends replicate, Phyrexian payments and cast triggers for this rule.
//!
//! A spell with no mana cost cannot be replicated for its mana cost, but can for a written one. How
//! many payments are of a written cost is kept apart ([`Memo::GrantedReplicateCost`]). Each granted instance is paid separately and
//! queues its own copy trigger when the spell becomes cast (see CR 702.56b), using
//! [`Memo::GrantedReplicate`]. The copies are made even if the granting permanent leaves before the
//! trigger resolves, but not if it left as the spell was paid for.
//!
//! A Phyrexian symbol of the mana cost is one of the replicate cost too, and may be paid with life
//! each time that cost is (see CR 107.4f). Once the caster has said how often they pay for each
//! instance, one question asks how many of the repeated symbols they pay with 2 life
//! ([`CastStep::GrantedReplicateLife`], kept as [`Memo::GrantedReplicateLife`]). The symbols of the
//! mana cost itself were asked about before ([`super::phyrexian`]). Where a rule lets the caster pay
//! life for every symbol of that color, its own question counts these too
//! ([`super::color_for_life`]).

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_card::{Face, FaceIx, Governed, Hybrid, ManaCost, Prompt, Purpose, Words};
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
use crate::table::{Capability, GameTable};

use super::costs::total_cost;
use super::extra_payments;
use super::steps::top;

/// The step after any printed replicate: paying granted replicate instances when a
/// [`RuleKind::GrantReplicate`] rule applies to the spell, and otherwise
/// [`super::pay_more_for_counters::after_granted_replicate`].
#[inline]
pub(super) fn after_printed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> CastStep<L> {
    if t.rules_of(RuleKind::GrantReplicate).is_empty() {
        return super::pay_more_for_counters::after_granted_replicate(s, t, entry);
    }
    let StackItem::Spell {
        object, controller, ..
    } = entry.item
    else {
        return super::pay_more_for_counters::after_granted_replicate(s, t, entry);
    };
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
/// `player` ([`each_giver`]).
pub(super) fn instances<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> usize {
    let mut count = 0;
    each_giver(s, t, player, slot, &mut |_, _| count += 1);
    count
}

/// Calls `found` for each [`RuleKind::GrantReplicate`] rule instance that applies to the spell in
/// `slot`, the spell on top of the stack, cast by `player`: one for each permanent that makes the
/// rule, with that permanent, and one for each emblem or resolved effect that does, with `None`. A
/// rule that has the spell replicated for its mana cost gives nothing to one that has none.
#[allow(
    clippy::disallowed_methods,
    reason = "reads whether the face being cast has a mana cost"
)]
fn each_giver<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    found: &mut dyn FnMut(Option<L::Slot>, RuleId),
) {
    let in_force = (s.rules_for(player)).common(t.rules_of(RuleKind::GrantReplicate));
    if in_force.is_empty() {
        return;
    }
    let accepts = |&id: &RuleId, words: &Words| {
        let spells = if let Governed::GrantReplicate(spells) = t.rule(id).what {
            let entry = top(s);
            if !t.def(entry.card()).face(entry.face()).has_mana_cost {
                return false;
            }
            spells
        } else if let Governed::GrantReplicateCost { spells, .. } = t.rule(id).what {
            spells
        } else {
            unreachable!("a rule of kind GrantReplicate");
        };
        spells.matches(s, t, slot, player, words)
    };
    let mut unmade = in_force;
    rule_change::each_maker(
        s,
        t,
        RuleKind::GrantReplicate,
        &mut |maker, id, controller| {
            if !filter::is_for(&t.rule(id).players, player, controller) {
                return;
            }
            // Whatever its words accept, this maker accounts for the rule.
            unmade = unmade.without(Rules::NONE.with(id));
            if accepts(&id, &maker.map_or(Words::NONE, |maker| s.words_of(maker))) {
                found(maker, id);
            }
        },
    );
    for id in unmade.iter().filter(|id| accepts(id, &Words::NONE)) {
        found(None, id);
    }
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

/// The cost of the granted replicate that the rule change `rule` gives the spell cast as `face`, if
/// the rule writes it, and otherwise none: the replicate cost is then the mana cost.
fn written_cost(t: &GameTable, rule: RuleId) -> Option<ManaCost> {
    if let Governed::GrantReplicateCost { cost, .. } = t.rule(rule).what {
        Some(cost)
    } else {
        None
    }
}

/// Adds `times` copies of the cost `rep`, a replicate cost or one with no keyword, to `cost`, without the `life` of
/// their Phyrexian symbols that are paid with life. Those are never added, since `cost` may have no
/// room for them.
#[cold]
#[inline(never)]
pub(super) fn add_times<S: SymbolCount>(
    rep: ManaCost<u64>,
    mut cost: ManaCost<u64, S>,
    times: u64,
    life: u8,
) -> Result<ManaCost<u64, S>, Full> {
    if times == 0 {
        return Ok(cost);
    }
    let color = rep.phyrexian_color();
    let phyrexian_pair = rep.hybrid.phyrexian_pair().map(usize::from);
    let add = |base: u64, each: u8, of_life: bool| {
        let life = if of_life { life.into() } else { 0 };
        u64::from(each)
            .checked_mul(times)
            .and_then(|scaled| base.checked_add(scaled.saturating_sub(life)))
            .ok_or_else(Full::here)
    };
    cost.generic = rep
        .generic
        .checked_mul(times)
        .and_then(|scaled| cost.generic.checked_add(scaled))
        .ok_or_else(Full::here)?;
    for (index, (sum, each)) in cost.symbols.iter_mut().zip(rep.symbols).enumerate() {
        *sum = S::try_from(add((*sum).into(), each, color == Some(index))?)
            .map_err(|_| Full::here())?;
    }
    for (pair, _) in rep.hybrid.pairs() {
        let index = vellum_card::Hybrid::pair(pair).expect("a hybrid pair");
        let of_life = phyrexian_pair == Some(index);
        let sum = add(cost.hybrid.count(index), rep.hybrid.count(index), of_life)?;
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
    if rep.hybrid.has_colorless_hybrid() {
        let times = u8::try_from(times).unwrap_or(u8::MAX);
        let counts = std::array::from_fn(|color| {
            let more = rep.hybrid.colorless_hybrid(color).saturating_mul(times);
            cost.hybrid.colorless_hybrid(color).saturating_add(more)
        });
        cost.hybrid = cost.hybrid.with_colorless_hybrid(counts);
    }
    Ok(cost)
}

/// How many of the granted replicate payments remembered on the spell in `slot` are of its mana cost,
/// and not of a written one.
fn of_mana_cost<L: Layout>(s: &State<L>, slot: L::Slot) -> u64 {
    let written = s.written_replicates(slot);
    let written = written.fold(0_u64, |sum, (_, times)| sum.saturating_add(times.to_u64()));
    (s.granted_replicate_total(slot)).saturating_sub(written)
}

/// Adds the written replicate costs that the spell in `slot` remembers being paid to `cost`.
fn add_written<L: Layout, S: SymbolCount>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    mut cost: ManaCost<u64, S>,
) -> Result<ManaCost<u64, S>, Full> {
    for (rule, times) in s.written_replicates(slot) {
        let written = written_cost(t, rule).expect("a rule with a replicate cost of its own");
        cost = add_times(written.map_generic(u64::from), cost, times.to_u64(), 0)?;
    }
    Ok(cost)
}

/// Adds the granted replicate costs already remembered on `spell` to `cost`, less the Phyrexian
/// symbols of them that are paid with life.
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
    if s.granted_replicate_total(spell) == 0 {
        return Ok(cost);
    }
    let cost = add_written(s, t, spell, cost)?;
    let life = s.granted_replicate_life(spell);
    add_times::<u8>(replicate_cost(face, x), cost, of_mana_cost(s, spell), life)
}

/// How many Phyrexian symbols the granted replicate costs remembered on the spell on top of the
/// stack repeat, as far as one question can list them ([`Casting::MOST_LIFE_FOR`]): none where a rule
/// lets the caster pay life for every symbol of their color, which asks about them all at once
/// ([`super::color_for_life`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana cost of the face being cast"
)]
fn repeated_symbols<L: Layout>(s: &State<L>, t: &GameTable) -> u8 {
    let entry = top(s);
    let StackItem::Spell {
        object, card, face, ..
    } = entry.item
    else {
        return 0;
    };
    if !t.can(Capability::Phyrexian) {
        return 0;
    }
    let cost = t.def(card).face(face).cost;
    let ruled = super::color_for_life::color_to_cast(s, t, entry.controller());
    if ruled.is_some_and(|ruled| cost.phyrexian_color() == Some(ruled.index())) {
        return 0;
    }
    let symbols = of_mana_cost(s, object.slot).saturating_mul(cost.phyrexian().into());
    u8::try_from(symbols)
        .unwrap_or(u8::MAX)
        .min(Casting::<L>::MOST_LIFE_FOR)
}

/// How many Phyrexian symbols of the granted replicate costs of `entry` are paid with 2 life each.
#[inline]
pub(super) fn symbols_for_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> u16 {
    if t.rules_of(RuleKind::GrantReplicate).is_empty() {
        return 0;
    }
    (entry.spell()).map_or(0, |spell| s.granted_replicate_life(spell.slot).into())
}

/// Whether the caster can pay for the spell on top of the stack as `c` chose and as it remembers its
/// payments, with the life that its repeated Phyrexian symbols take among all the life it costs.
fn payable<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Result<bool, Full> {
    let entry = top(s);
    let has_life = symbols_for_life(s, t, entry) == 0
        || super::target_life::pays(s, t, c.player, super::owed::beside(s, t, entry, c));
    // The largest layout can't state a cost of more than seven symbols of one hybrid pair either.
    let too_large = size_of::<L::Count>() > 1 && total_cost(s, t, entry, c).is_err();
    Ok(has_life && !too_large && extra_payments::payable(s, t, c)?)
}

/// Whether the caster can pay for the spell on top of `trial`, a copy of the game, once some number
/// of its repeated Phyrexian symbols are paid with life, and has it remember the least such number. The
/// search begins at the number remembered: one more replicate payment takes no less life.
fn payable_with_life<L: Layout>(
    trial: &mut State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<bool, Full> {
    if payable(trial, t, c)? {
        return Ok(true);
    }
    let Some(spell) = top(trial).spell() else {
        return Ok(false);
    };
    for life in trial.granted_replicate_life(spell.slot) + 1..=repeated_symbols(trial, t) {
        trial.set_granted_replicate_life(spell.slot, life)?;
        if payable(trial, t, c)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the caster can still pay for the spell that `c` is casting, at a step of its granted
/// replicate at which it has yet to say how many of the repeated symbols are paid with life.
#[cold]
#[inline(never)]
pub(super) fn still_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<bool, Full> {
    if !matches!(
        c.step,
        CastStep::GrantedReplicate { .. } | CastStep::GrantedReplicateLife
    ) {
        return Ok(false);
    }
    payable_with_life(&mut s.clone(), t, &extra_payments::announced(c))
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
    let written = top(s).spell().and_then(|spell| {
        let (_, rule) = instance(s, t, c.player, spell.slot, left)?;
        written_cost(t, rule).map(|_| rule)
    });
    let max = extra_payments::most(
        s,
        t,
        c,
        |trial, slot| {
            if let Some(rule) = written {
                trial.add_written_replicate(slot, rule, L::Count::from(1_u8))?;
            }
            trial.add_granted_replicate(slot)
        },
        &mut |trial, chosen| payable_with_life(trial, t, chosen),
    )?;
    if max.is_zero() {
        after_counts(s, t, c)
    } else {
        c.step = CastStep::GrantedReplicate { most: max, left };
        Ok(())
    }
}

/// Goes on once every instance has its number of payments: to how many of the repeated Phyrexian
/// symbols are paid with life, where there are any, and otherwise to
/// [`super::pay_more_for_counters::after_granted_replicate`].
fn after_counts<L: Layout>(s: &State<L>, t: &GameTable, c: &mut Casting<L>) -> Result<(), Full> {
    if repeated_symbols(s, t) > 0 {
        c.step = CastStep::GrantedReplicateLife;
        Ok(())
    } else {
        c.step = super::pay_more_for_counters::after_granted_replicate(s, t, top(s));
        super::steps::settle_optional_payment(s, t, c)
    }
}

/// The answers to [`CastStep::GrantedReplicateLife`]: each number of the repeated Phyrexian symbols
/// that the caster can pay with 2 life each, from none up, where the rest of the cost can then be
/// paid (see CR 107.4f).
fn life_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let chosen = extra_payments::announced(c);
    let mut trial = s.clone();
    if let Some(spell) = top(s).spell() {
        for life in 0..=repeated_symbols(s, t) {
            trial.set_granted_replicate_life(spell.slot, life)?;
            if payable(&trial, t, &chosen)? {
                out.push(Opt::Number(L::Count::from(life)))?;
            }
        }
    }
    if out.is_empty() {
        // The payments were offered as payable, so some number pays: mana asks nothing of the
        // player's life.
        out.push(Opt::Number(L::Count::ZERO))?;
    }
    Ok(out)
}

/// The question of [`CastStep::GrantedReplicateLife`], asked as the one about the Phyrexian symbols of
/// the mana cost is ([`super::phyrexian`]). Its cost is what the replicate payments add, and its count
/// names the color of the symbols, since a cost holds no more than three as Phyrexian ones.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana cost of the face being cast"
)]
pub(super) fn life_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let StackItem::Spell {
        object, card, face, ..
    } = entry.item
    else {
        unreachable!("a spell being cast");
    };
    let cast_face = t.def(card).face(face);
    let total = of_mana_cost(s, object.slot);
    let none = <L::Mana as SymbolCount>::from_printed(ManaCost::NONE.map_generic(u64::from));
    let cost = add_times(replicate_cost(cast_face, entry.x.to_u64()), none, total, 0)?;
    let color = cast_face.cost.phyrexian_color().or_else(|| {
        let pair = cast_face.cost.hybrid.phyrexian_pair()?;
        // Either color of a hybrid symbol names it.
        usize::try_from(Hybrid::PAIRS[usize::from(pair)].trailing_zeros()).ok()
    });
    let named = color.map_or(0, |color| u16::try_from(color + 1).expect("a color"));
    let prompt = Prompt::new(Purpose::PhyrexianCost)
        .cost(cost.prompt_cost())
        .most(repeated_symbols(s, t).into())
        .count(named);
    let options = life_options(s, t, c)?;
    Ok(Decision::options(
        c.player,
        DecisionKind::Mode,
        options,
        prompt,
    ))
}

/// Records how many of the repeated Phyrexian symbols are paid with life, the answer to
/// [`CastStep::GrantedReplicateLife`], and goes on.
#[cold]
#[inline(never)]
pub(super) fn answer_life<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    symbols: u8,
) -> Result<(), Full> {
    if let Some(spell) = top(s).spell() {
        s.set_granted_replicate_life(spell.slot, symbols)?;
    }
    c.step = super::pay_more_for_counters::after_granted_replicate(s, t, top(s));
    super::steps::settle_optional_payment(s, t, c)
}

/// Builds the number decision for [`CastStep::GrantedReplicate`], of the instance asked about when
/// `left` more are to come.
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
    left: u8,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let StackItem::Spell {
        object, card, face, ..
    } = entry.item
    else {
        unreachable!("a spell being cast");
    };
    let written =
        instance(s, t, c.player, object.slot, left).and_then(|(_, rule)| written_cost(t, rule));
    let cost = written.unwrap_or_else(|| t.def(card).face(face).cost);
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let max = u16::try_from(most.to_u64()).map_err(|_| Full::here())?;
    for n in 0..=max {
        out.push(Opt::Number(
            L::Count::try_from_u64(u64::from(n)).ok_or_else(Full::here)?,
        ))?;
    }
    let prompt = Prompt::new(Purpose::Replicate).cost(cost).most(max);
    Ok(Decision::options(c.player, DecisionKind::Mode, out, prompt))
}

/// Records the player's answer to [`CastStep::GrantedReplicate`] and advances to the next
/// instance or to [`super::pay_more_for_counters::after_granted_replicate`].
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
        let instance = instance(s, t, c.player, spell.slot, left);
        if let Some((_, rule)) = instance
            && written_cost(t, rule).is_some()
        {
            s.add_written_replicate(spell.slot, rule, n)?;
        }
        let giver = instance.and_then(|(giver, _)| giver);
        s.remember(spell.slot, Memo::GrantedReplicate(n, giver))?;
    }
    if left > 0 {
        settle(s, t, c, left - 1)
    } else {
        after_counts(s, t, c)
    }
}

/// The rule change that gives the instance asked about when `left` more are to come, with the
/// permanent that makes it, if one does: the instances are asked about from the last to the first.
fn instance<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    left: u8,
) -> Option<(Option<L::Slot>, RuleId)> {
    let mut place = 0;
    let mut found = None;
    each_giver(s, t, player, slot, &mut |maker, rule| {
        if place == usize::from(left) {
            found = Some((maker, rule));
        }
        place += 1;
    });
    found
}

/// Enqueues one separate replicate copy trigger for each granted replicate instance that was paid
/// (see CR 702.56b) and that the spell still has as it becomes cast (see CR 601.2i): the permanent
/// that gave it may have been sacrificed for the spell. Each payment is matched with the permanent
/// that gives its instance, since another instance may have been paid for another number of times.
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
    let mut payments: L::Queue<(L::Count, Option<L::Slot>), 16> = Default::default();
    for payment in s.granted_replicates(object.slot) {
        payments.push(payment)?;
    }
    if payments.is_empty() {
        return Ok(());
    }
    crate::continuous::layers::refresh(s, t, sink)?;
    let mut givers: L::Queue<Option<L::Slot>, 16> = Default::default();
    let mut room = Ok(());
    each_giver(s, t, controller, object.slot, &mut |giver, _| {
        if room.is_ok() {
            room = givers.push(giver);
        }
    });
    room?;
    let payments = payments.as_slice();
    for (place, &(amount, giver)) in payments.iter().enumerate() {
        // The payments for the instances of one giver are for as many as it still gives.
        let earlier = (payments[..place].iter()).filter(|&&(_, other)| other == giver);
        let given = (givers.as_slice().iter()).filter(|&&other| other == giver);
        if earlier.count() >= given.count() {
            continue;
        }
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
