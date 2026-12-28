//! Paying any amount of extra mana as an additional cost to cast a spell for additional counters
//! on the permanent it enters as ([`Governed::PayMoreForCounters`]).
//!
//! Implements: none. Extends casting steps and entering replacement for extra-mana counter costs.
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

use super::costs::{Payability, total_cost};
use super::steps::top;
use super::targets::costs as target_costs;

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
    let (count, counter) = instances(s, t, controller, object.slot);
    if let Some(counter) = counter
        && count > 0
    {
        CastStep::PayMoreForCounters {
            most: L::Count::ZERO,
            counter,
            left: u8::try_from(count - 1).unwrap_or(u8::MAX),
        }
    } else {
        super::modal::first(s, t, entry)
    }
}

/// How many [`RuleKind::PayMoreForCounters`] rule instances apply to the spell in `slot` cast by
/// `player` (one for each permanent or emblem maker, plus any resolved effect), and the counter
/// kind they grant.
pub(super) fn instances<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> (usize, Option<CounterKind>) {
    let in_force = (s.rules_for(player)).common(t.rules_of(RuleKind::PayMoreForCounters));
    if in_force.is_empty() {
        return (0, None);
    }
    let mut counter = None;
    let mut accepts = |&id: &RuleId| {
        let Governed::PayMoreForCounters {
            spells,
            counter: kind,
        } = t.rule(id).what
        else {
            unreachable!("a rule of kind PayMoreForCounters");
        };
        if spells.matches(s, t, slot, player, &Words::NONE) {
            if counter.is_none() {
                counter = Some(kind);
            }
            true
        } else {
            false
        }
    };
    let mut made = 0;
    let mut unmade = in_force;
    rule_change::each_maker(
        s,
        t,
        RuleKind::PayMoreForCounters,
        &mut |_, id, controller| {
            if filter::is_for(&t.rule(id).players, player, controller) && accepts(&id) {
                made += 1;
                unmade = unmade.without(Rules::NONE.with(id));
            }
        },
    );
    let rest = unmade.iter().filter(|id| accepts(id)).count();
    (made + rest, counter)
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
    let max = max_extra(s, t, c)?;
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

/// The greatest amount of extra generic mana the player can pay on top of the spell's current
/// cost.
fn max_extra<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Result<L::Count, Full> {
    let entry = top(s);
    let payability = Payability::of(s, t, entry);
    let option_limit = <L::Queue<Opt<L>, OPTIONS> as Queue<_>>::CAPACITY
        .saturating_sub(1)
        .min(usize::from(u16::MAX));
    let base = Casting {
        step: CastStep::TargetCount,
        ..*c
    };
    let base_cost = total_cost(s, t, entry, &base)?;
    for delta in 1..=option_limit as u64 + 1 {
        let trial_generic = base_cost
            .generic
            .to_u64()
            .checked_add(delta)
            .and_then(|g| i64::try_from(g).ok())
            .and_then(L::Mana::try_from_i64);
        let Some(generic) = trial_generic else {
            return L::Count::try_from_u64(delta - 1).ok_or_else(Full::here);
        };
        let trial = base_cost.map_generic(|_| generic);
        if !target_costs::covers(s, t, &base, entry, &payability, trial)? {
            return L::Count::try_from_u64(delta - 1).ok_or_else(Full::here);
        }
    }
    L::Count::try_from_u64(option_limit as u64).ok_or_else(Full::here)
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
    if left > 0 {
        settle(s, t, c, counter, left - 1)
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
