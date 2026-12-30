//! "As an additional cost to cast this spell, you may pay [cost] any number of times", with no
//! keyword ([`CastingOption::Repeated`]): how many times the caster pays each such cost of the
//! spell, what the payments add to its total cost, and what a copy of the spell keeps of them.
//!
//! Implements: none. Extends the announcement of additional costs for costs that no keyword names.
//!
//! A spell may have two of these costs. Its caster is asked for a number for each, in the order the
//! card lists them, before the spell's modes and targets (see CR 601.2b). Each number is kept on the
//! spell ([`vellum_kernel::memos::Memo::TimesPaid`]) as it is announced, so the total cost of the
//! next question counts it. The cost is no kicker cost, so the spell is not kicked however often it
//! is paid.

use vellum_card::{ManaCost, Prompt, Purpose, TargetSpec};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::card::{CastingOption, Face};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::{CastStep, Casting, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};

use super::extra_payments;
use super::steps::top;
use super::targets::{costs as target_costs, target_options};

/// The costs of `face` that may be paid any number of times, in the order the card lists them.
fn costs_of(face: &Face) -> impl Iterator<Item = ManaCost> + '_ {
    vellum_card::OneAtATime(face.casting.iter().filter_map(|option| {
        if let CastingOption::Repeated(cost) = *option {
            Some(cost)
        } else {
            None
        }
    }))
}

/// The cost at `index` among those of the spell `entry` that may be paid any number of times.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the costs of the face being cast"
)]
fn cost_at<L: Layout>(t: &GameTable, entry: &StackEntry<L>, index: u8) -> Option<ManaCost> {
    let StackItem::Spell { card, face, .. } = entry.item else {
        return None;
    };
    costs_of(t.def(card).face(face)).nth(usize::from(index))
}

/// The step that asks for the number at `index`, or the step after them all.
#[cold]
#[inline(never)]
pub(super) fn step<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    index: u8,
) -> CastStep<L> {
    if cost_at(t, entry, index).is_some() {
        CastStep::Repeated {
            most: L::Count::ZERO,
            index,
        }
    } else {
        super::given_replicate::after_printed(s, t, entry)
    }
}

/// Settles [`CastStep::Repeated`] without asking about a cost that the player can't pay even once,
/// and goes on to the next one, or to what follows them.
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    index: u8,
) -> Result<(), Full> {
    let most = most(s, t, c, index)?;
    if most.is_zero() {
        next(s, t, c, index)
    } else {
        c.step = CastStep::Repeated { most, index };
        Ok(())
    }
}

/// The greatest number of times the player can pay the cost at `index` on top of the spell's cost and
/// of what they announced already. Where the payments say how many targets the spell has, each
/// different ([`TargetSpec::counts_payments`]), there are no more payments than there are targets for
/// them ([CR 601.2c]).
///
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
pub(super) fn most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    index: u8,
) -> Result<L::Count, Full> {
    let counted = super::steps::target_spec(s, t, top(s), c.spec)
        .filter(|spec| spec.counts_payments())
        .map(|_| target_options(s, t, c).count(s));
    extra_payments::most(
        s,
        t,
        c,
        |trial, spell| trial.add_time_paid(spell, index),
        &mut |trial, chosen| {
            if let Some(there_are) = counted {
                let entry = top(trial);
                let targets = targets_of(trial, entry);
                if targets > there_are {
                    return Ok(false);
                }
                // More targets may cost more than one does.
                let count = u8::try_from(targets).unwrap_or(u8::MAX);
                if target_costs::priced(t)
                    && !target_costs::payable_with(trial, t, chosen, entry, count)?
                {
                    return Ok(false);
                }
            }
            extra_payments::payable(trial, t, chosen)
        },
    )
}

/// The question of [`CastStep::Repeated`]: how many times to pay the cost at `index`, from 0 up to
/// `most`.
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    most: L::Count,
    index: u8,
) -> Result<Decision<L>, Full> {
    let cost = cost_at(t, top(s), index).expect("a cost paid any number of times");
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let most = u16::try_from(most.to_u64()).map_err(|_| Full::here())?;
    for n in 0..=most {
        out.push(Opt::Number(
            L::Count::try_from_u64(u64::from(n)).ok_or_else(Full::here)?,
        ))?;
    }
    let prompt = Prompt::new(Purpose::RepeatedCost).cost(cost).most(most);
    Ok(Decision::options(c.player, DecisionKind::Mode, out, prompt))
}

/// Keeps the number the player announced for the cost at `index` on the spell, and goes on.
#[cold]
#[inline(never)]
pub(super) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    times: L::Count,
    index: u8,
) -> Result<(), Full> {
    if !times.is_zero()
        && let Some(spell) = top(s).spell()
    {
        s.remember(
            spell.slot,
            vellum_kernel::memos::Memo::TimesPaid(index, times),
        )?;
    }
    next(s, t, c, index)
}

/// Goes on from the cost at `index`: to the next one, or to what follows them.
fn next<L: Layout>(s: &State<L>, t: &GameTable, c: &mut Casting<L>, index: u8) -> Result<(), Full> {
    c.step = step(s, t, top(s), index + 1);
    super::steps::settle_optional_payment(s, t, c)
}

/// Adds to `cost` each cost of `face` that the caster of `spell` announced payments of, as many times
/// as they did (see CR 601.2f).
#[inline]
pub(super) fn add_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: L::Slot,
    face: &Face,
    cost: ManaCost<u64>,
) -> Result<ManaCost<u64>, Full> {
    if !t.can(Capability::Replicate) || s.times_paid_total(spell) == 0 {
        return Ok(cost);
    }
    let mut total = cost;
    for (index, each) in (0..).zip(costs_of(face)) {
        let times = s.times_paid(spell, index).to_u64();
        total =
            super::given_replicate::add_times::<u8>(each.map_generic(u64::from), total, times, 0)?;
    }
    Ok(total)
}

/// How many targets the spell `entry` has where its payments say it: one, and one more for each
/// payment of any of the costs.
fn targets_of<L: Layout>(s: &State<L>, entry: &StackEntry<L>) -> u64 {
    entry
        .spell()
        .map_or(1, |spell| s.times_paid_total(spell.slot).saturating_add(1))
}

/// The targets a spell of `spec` chooses, where its payments say how many, so that no number is
/// asked ([CR 601.2c]).
///
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
pub(super) fn paid_targets<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
) -> Option<u8> {
    spec.counts_payments()
        .then(|| u8::try_from(targets_of(s, entry)).unwrap_or(u8::MAX))
}

/// What the caster of the spell in `slot` paid any number of times, for a copy of the spell to be
/// given ([`give`]). It is empty, and allocates nothing, for any other spell.
#[inline]
pub(crate) fn paid<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Vec<(u8, L::Count)> {
    if t.can(Capability::Replicate) {
        s.all_times_paid(slot).collect()
    } else {
        Vec::new()
    }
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
    paid: &[(u8, L::Count)],
    slot: L::Slot,
) -> Result<(), Full> {
    for &(index, times) in paid {
        s.remember(slot, vellum_kernel::memos::Memo::TimesPaid(index, times))?;
    }
    Ok(())
}
