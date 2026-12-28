//! Paying any amount of extra mana as an additional cost to cast a spell for additional counters
//! on the permanent it enters as ([`Governed::PayMoreForCounters`]).
//!
//! Implements: none. Extends casting steps, spell copies and entering for extra-mana counter costs.
//!
//! Each permanent or emblem with this rule is paid separately. The amount paid is stored on the
//! spell ([`vellum_kernel::memos::Memo::PaidCounters`]) and read when the permanent enters, so it
//! applies even if the permanent that granted the cost leaves before the spell resolves, and it
//! does nothing for permanents put onto the battlefield without being cast.

use vellum_card::{CounterKind, Governed, ManaCost, Prompt, Purpose, Words};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::continuous::rule_change;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::{self, Evaluate as _};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Entry;
use crate::state::{CastStep, Casting, RuleId, RuleKind, Rules, StackEntry, StackItem, State};
use crate::table::GameTable;

use super::extra_payments;
use super::steps::top;

/// The step after any printed or granted replicate: paying extra mana for counters when a
/// [`RuleKind::PayMoreForCounters`] rule applies to the spell, and otherwise the modes or targets.
#[inline]
pub(super) fn after_granted_replicate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> CastStep<L> {
    if t.rules_of(RuleKind::PayMoreForCounters).is_empty() {
        return super::modal::first(s, t, entry);
    }
    let StackItem::Spell {
        object, controller, ..
    } = entry.item
    else {
        return super::modal::first(s, t, entry);
    };
    let mut kinds = 0..;
    let mut last = None;
    each_instance(s, t, controller, object.slot, &mut |counter| {
        last = kinds.next().map(|left| (left, counter));
    });
    match last {
        Some((left, counter)) => CastStep::PayMoreForCounters {
            most: L::Count::ZERO,
            counter,
            left,
        },
        None => super::modal::first(s, t, entry),
    }
}

/// Calls `found` with the counter kind of each [`RuleKind::PayMoreForCounters`] rule instance that
/// applies to the spell in `slot` cast by `player`: one for each permanent or emblem that makes the
/// rule, and one for each other rule in force, which a resolved effect made.
fn each_instance<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    found: &mut dyn FnMut(CounterKind),
) {
    let in_force = (s.rules_for(player)).common(t.rules_of(RuleKind::PayMoreForCounters));
    if in_force.is_empty() {
        return;
    }
    let counter_of = |id: RuleId| {
        let Governed::PayMoreForCounters { spells, counter } = t.rule(id).what else {
            unreachable!("a rule of kind PayMoreForCounters");
        };
        (spells.matches(s, t, slot, player, &Words::NONE)).then_some(counter)
    };
    let mut unmade = in_force;
    rule_change::each_maker(
        s,
        t,
        RuleKind::PayMoreForCounters,
        &mut |_, id, controller| {
            if filter::is_for(&t.rule(id).players, player, controller)
                && let Some(counter) = counter_of(id)
            {
                found(counter);
                unmade = unmade.without(Rules::NONE.with(id));
            }
        },
    );
    for id in unmade.iter() {
        if let Some(counter) = counter_of(id) {
            found(counter);
        }
    }
}

/// The counter kind of the instance asked about when `left` more are to come: the instances are
/// asked about from the last to the first.
fn counter_of_instance<L: Layout>(s: &State<L>, t: &GameTable, left: u8) -> Option<CounterKind> {
    let entry = top(s);
    let mut before = left;
    let mut counter = None;
    each_instance(s, t, entry.controller(), entry.spell()?.slot, &mut |kind| {
        if counter.is_none() {
            match before.checked_sub(1) {
                Some(fewer) => before = fewer,
                None => counter = Some(kind),
            }
        }
    });
    counter
}

/// Settles [`CastStep::PayMoreForCounters`] without asking when the player cannot afford even one
/// additional generic mana.
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    counter: CounterKind,
    left: u8,
) -> Result<(), Full> {
    let max = extra_payments::most(
        s,
        t,
        c,
        |trial, spell| trial.add_paid_counters(spell, counter, L::Count::from(1_u8)),
        &mut |trial, chosen| extra_payments::payable(trial, t, chosen),
    )?;
    if max.is_zero() {
        c.step = super::modal::first(s, t, top(s));
    } else {
        c.step = CastStep::PayMoreForCounters {
            most: max,
            counter,
            left,
        };
    }
    Ok(())
}

/// Builds the number decision for [`CastStep::PayMoreForCounters`].
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(c: &Casting<L>, most: L::Count) -> Result<Decision<L>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let max = u16::try_from(most.to_u64()).map_err(|_| Full::here())?;
    for n in 0..=max {
        out.push(Opt::Number(
            L::Count::try_from_u64(u64::from(n)).ok_or_else(Full::here)?,
        ))?;
    }
    let prompt = Prompt::new(Purpose::PayMoreForCounters).most(max);
    Ok(Decision::options(c.player, DecisionKind::Mode, out, prompt))
}

/// Records the player's answer to [`CastStep::PayMoreForCounters`] and advances to the next
/// instance or to the modes/targets.
#[cold]
#[inline(never)]
pub(super) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    n: L::Count,
    counter: CounterKind,
    left: u8,
) -> Result<(), Full> {
    if !n.is_zero()
        && let Some(spell) = top(s).spell()
    {
        s.add_paid_counters(spell.slot, counter, n)?;
    }
    if let Some(left) = left.checked_sub(1)
        && let Some(counter) = counter_of_instance(s, t, left)
    {
        settle(s, t, c, counter, left)
    } else {
        c.step = super::modal::first(s, t, top(s));
        Ok(())
    }
}

/// Adds the extra generic mana remembered from [`Memo::PaidCounters`] to `cost`.
#[inline]
pub(super) fn add_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: L::Slot,
    cost: ManaCost<u64>,
) -> ManaCost<u64> {
    if t.rules_of(RuleKind::PayMoreForCounters).is_empty() {
        return cost;
    }
    let extra = s.paid_counters_total(spell);
    if extra == 0 {
        return cost;
    }
    cost.map_generic(|g| g.saturating_add(extra))
}

/// Applies the additional counters paid for a spell to its entering permanent (see CR 614.1c).
/// Runs zero work in a game with no [`RuleKind::PayMoreForCounters`] rule.
#[inline]
pub(crate) fn entering_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: &mut Entry<L>,
) -> Result<(), Full> {
    if t.rules_of(RuleKind::PayMoreForCounters).is_empty() {
        return Ok(());
    }
    for (counter, count) in s.paid_counters(slot) {
        entry.enters_with(counter, count)?;
    }
    Ok(())
}

/// What the caster of the spell in `slot` paid for counters, for a copy of the spell to be given
/// ([`give`]). It is empty, and allocates nothing, in a game with no
/// [`RuleKind::PayMoreForCounters`] rule.
#[inline]
pub(crate) fn paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Vec<(CounterKind, L::Count)> {
    if t.rules_of(RuleKind::PayMoreForCounters).is_empty() {
        return Vec::new();
    }
    s.paid_counters(slot).collect()
}

/// Makes the copy of a spell in `slot` remember what was `paid` for the spell
/// (see [CR 707.10]): "A copy of a spell or ability copies both the characteristics of the spell or
/// ability and all decisions made for it, including modes, targets, the value of X, and additional
/// or alternative costs."
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
#[inline]
pub(crate) fn give<L: Layout>(
    s: &mut State<L>,
    paid: &[(CounterKind, L::Count)],
    slot: L::Slot,
) -> Result<(), Full> {
    for &(counter, count) in paid {
        s.add_paid_counters(slot, counter, count)?;
    }
    Ok(())
}
