//! Announces divided damage or counter shares after targets and before costs, for spells and
//! abilities.
//!
//! Implements: none. Uses the parent module’s casting rules to announce divided shares.
//!
//! See [CR 601.2d]: "If the spell requires the player to divide or distribute
//! an effect (such as damage or counters) among one or more targets, the player announces the
//! division. Each of these targets must receive at least one of whatever is being divided."
//! Triggered abilities make the same announcement (see CR 603.3d).
//!
//! [CR 601.2d]: https://yawgatog.com/resources/magic-rules/#R6012d

use core::cell::Cell;

use vellum_card::{
    Amount, Behavior, Castings, DamageInstruction, DividedTotal, Effect, Prompt, Purpose, SpecIx,
    TargetSpec,
};

use crate::decision::{Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::layout::{Layout, Number, Queue, UnsignedNumber};
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, Shares, StackEntry, State, Target, TargetPlace, placed};
use crate::table::{Capability, GameTable};

use super::steps::{advance, finish_announcing, top};
use super::targets::{aimed, costs as target_costs};

/// The division, if any, announced for `spec` on `entry`: the prompt purpose and the total.
fn division<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    entry: &StackEntry<L>,
    spec: SpecIx,
) -> Option<(Purpose, DividedTotal)> {
    let ability = entry.ability_in(table)?;
    let (effect, local) = if let Some(modal) = ability.modes() {
        let picks = state.entry_modes(entry);
        let (mode, local) = modal.target(picks, spec)?;
        (mode.effect, local)
    } else {
        let Behavior::Data(effect) = ability.body() else {
            return None;
        };
        (effect, spec)
    };
    divided_by(effect, local)
}

/// The division `effect` makes among the targets of its spec at `local`, if any.
pub(super) fn divided_by(effect: &Effect, local: SpecIx) -> Option<(Purpose, DividedTotal)> {
    let found = Cell::new(None);
    let _ = effect.any(&|instruction| {
        let hit = if let Effect::DealDamage {
            amount: Amount::Divided { spec: ix, total },
            ..
        } = *instruction
            && ix == local
        {
            Some((Purpose::DivideDamage, total))
        } else if let Effect::AddCounters {
            count: Amount::Divided { spec: ix, total },
            ..
        } = *instruction
            && ix == local
        {
            Some((Purpose::DistributeCounters, total))
        } else if let Effect::Damage(DamageInstruction::PreventDamage {
            prevention: vellum_card::Prevention::NextAmount(&Amount::Divided { spec: ix, total }),
            ..
        }) = *instruction
            && ix == local
        {
            Some((Purpose::DivideDamage, total))
        } else {
            None
        };
        if hit.is_some() {
            found.set(hit);
            true
        } else {
            false
        }
    });
    found.get()
}

/// The most targets the spec at `local` can have where `effect`, of the spell in `spell` that
/// `player` would cast, divides an amount among them that it counts itself, since each receives at
/// least one (see CR 601.2d). None where it divides no such amount.
#[cold]
#[inline(never)]
pub(super) fn most_shares<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    effect: &Effect,
    local: SpecIx,
    spell: (L::Slot, Castings),
    player: Seat,
    x: u64,
) -> Result<Option<u8>, Full> {
    let Some((_, DividedTotal::Of(amount) | DividedTotal::UpTo(amount))) =
        divided_by(effect, local)
    else {
        return Ok(None);
    };
    let (slot, costs) = spell;
    let x = L::Count::try_from_u64(x).ok_or(Full::here())?;
    let total = interpret::amount_for_x(state, table, slot, player, Some(costs), *amount, x)?;
    Ok(Some(u8::try_from(total).unwrap_or(u8::MAX)))
}

/// Whether every amount `effect` divides among those of `targets` that are "X target" things leaves
/// at least one for each of them when X is `x`, since each target receives at least one (see CR 601.2d): Meteor
/// Swarm's 8 damage can't be divided among nine targets.
#[cold]
#[inline(never)]
pub(super) fn shares_allow_x(effect: &Effect, targets: &[TargetSpec], x: u64) -> bool {
    (targets.iter().enumerate())
        .filter(|(_, spec)| spec.exactly_x)
        .all(|(n, _)| {
            let local = SpecIx::new(u8::try_from(n).expect("target spec index fits u8"));
            !matches!(divided_by(effect, local), Some((_, DividedTotal::Fixed(total))) if x > u64::from(total))
        })
}

/// The total divided, as the announcement reads it (see CR 601.2d).
fn total_of<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    entry: &StackEntry<L>,
    total: DividedTotal,
) -> Result<L::Count, Full> {
    Ok(match total {
        DividedTotal::Fixed(n) => L::Count::from(n),
        DividedTotal::X => entry.x,
        // What the reflexive ability carries, which its payment settled.
        DividedTotal::Carried => entry.info().map_or(L::Count::ZERO, |info| info.amount),
        DividedTotal::Of(amount) | DividedTotal::UpTo(amount) => {
            // A spell reads it as itself: "where X is the number of creature cards in your
            // graveyard as you cast this spell".
            let source = entry
                .object()
                .expect("a spell or an ability that reads an amount has a source");
            let costs = entry.spell().map(|_| entry.costs());
            let value = interpret::amount_for_entry(
                state,
                table,
                source.slot,
                entry.controller(),
                costs,
                *amount,
                entry.x,
                entry.paid(),
            )?;
            L::Count::try_from_u64(value.into()).ok_or(Full::here())?
        }
    })
}

/// Records every share of each division of an [`DividedTotal::Of`], [`DividedTotal::UpTo`] or
/// [`DividedTotal::Carried`]
/// amount that was not asked, the forced ones, so that the division stays as announced when the
/// amount changes before the ability resolves (see CR 601.2d). A chosen total is kept as the
/// share of the last target until here ([`total_chosen`]).
#[cold]
#[inline(never)]
pub(super) fn keep<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    let mut rest = 0;
    loop {
        let entry = top(s);
        let Some((place, target)) = placed(entry.targets.as_slice()).nth(rest) else {
            return Ok(());
        };
        let spec = target.spec();
        let len = group(entry, place).len();
        rest += len;
        let Some((
            _,
            total @ (DividedTotal::Of(_) | DividedTotal::UpTo(_) | DividedTotal::Carried),
        )) = division(s, t, entry, spec)
        else {
            continue;
        };
        let mut left = if matches!(total, DividedTotal::UpTo(_)) {
            let (last, _) = placed(entry.targets.as_slice())
                .nth(place.index() + len - 1)
                .expect("the last target of the group");
            let chosen = s.stack_shares(s.stack().len() - 1).get(last);
            // Unasked where the amount gives each target exactly one.
            chosen.max(L::Count::try_from_u64(len as u64).ok_or(Full::here())?)
        } else {
            total_of(s, t, entry, total)?
        };
        for offset in 0..len {
            let (place, _) = placed(top(s).targets.as_slice())
                .nth(place.index() + offset)
                .expect("a target of the group");
            let announced = s.stack_shares(s.stack().len() - 1).get(place);
            let share = if offset + 1 == len {
                left
            } else {
                announced.max(L::Count::ONE)
            };
            left -= share;
            s.announce_share(place, share)?;
        }
    }
}

/// The total of the shares announced to the targets of `spec`: what an amount divided as it
/// was announced comes to as it resolves ([`keep`]).
pub(crate) fn announced_total<L: Layout>(
    entry: &StackEntry<L>,
    shares: &Shares<L>,
    spec: SpecIx,
) -> L::Count {
    placed(entry.targets.as_slice())
        .filter(|&(_, target)| target.spec() == spec)
        .fold(L::Count::ZERO, |sum, (place, _)| sum + shares.get(place))
}

/// Whether `entry` divides damage or counters among the targets of `spec`, so that its total is
/// all that limits their number (see CR 601.2d).
pub fn divides_among<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    entry: &StackEntry<L>,
    spec: SpecIx,
) -> bool {
    division(state, table, entry, spec).is_some()
}

/// The most targets that the text of `spec`, a target of `entry`, allows. "Up to X" reads the X
/// announced, "up to that many" the number carried (see CR 601.2c).
pub(super) fn up_to<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &vellum_card::TargetSpec,
) -> Result<u8, Full> {
    // "Up to X target ..., where X is your devotion to black" counts it now (see CR 601.2c).
    if let Some(amount) = spec.up_to_amount {
        return Ok(total_of(s, t, entry, DividedTotal::Of(amount))?.to_u8_saturating());
    }
    let carried = (spec.up_to_carried.then(|| entry.info()).flatten())
        .map_or(0, |i| i.amount.to_u8_saturating());
    Ok(spec.most(entry.x.to_u8_saturating(), carried))
}

/// Asks how many targets the player chooses for `spec`. An amount divided among them, X
/// included, limits only how many there may be, since each receives at least one (see
/// CR 601.2d). "Any number of targets" still allows none (see CR 115.6): "A spell or ability
/// that requires targets may allow zero targets to be chosen."
pub(super) fn target_count_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    spec: &vellum_card::TargetSpec,
    candidates: u64,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let up_to = up_to(s, t, entry, spec)?;
    // "With total mana value X or less": as many as fit together.
    let candidates = match spec.total {
        Some(total) => {
            let objects = super::targets::target_options(s, t, c).objects;
            super::targets::together::most(s, t, entry, total, objects)
        }
        None => candidates,
    };
    let candidates = u8::try_from(candidates).unwrap_or(u8::MAX);
    let mut most = candidates.min(up_to);
    // Each target receives at least one of an amount divided (see CR 601.2d).
    if t.can(Capability::DividesDamage)
        && let Some((_, total @ (DividedTotal::Of(_) | DividedTotal::UpTo(_)))) =
            division(s, t, entry, c.spec)
    {
        most = most.min(total_of(s, t, entry, total)?.to_u8_saturating());
    }
    let min = spec.minimum;
    let mut list: L::Queue<Opt<L>, { crate::decision::OPTIONS }> = Default::default();
    if most > min && target_costs::priced(t) && entry.spell().is_some() {
        // Only the numbers of targets whose total cost is payable, as the targets change it.
        for n in target_costs::payable_counts(s, t, c, entry, min, most)? {
            list.push(Opt::Number(L::Count::from(n)))?;
        }
    } else if most > min && aimed::may_price(t, c, entry) {
        // The same for an activated ability, which may need a target to be payable at all.
        for n in aimed::payable_counts(s, t, c, entry, min, most)? {
            list.push(Opt::Number(L::Count::from(n)))?;
        }
    } else {
        // So does a strive spell, whose own cost rises with them.
        if t.can(Capability::SelfCostReduction) && most > min {
            most = super::strive::payable_most(s, t, entry, c, min, most)?;
        }
        for n in min..=most {
            list.push(Opt::Number(L::Count::from(n)))?;
        }
    }
    if list.len() > 1 && super::targets::required::possible(t) {
        let mut numbers = Vec::new();
        for number in list.iter() {
            if let Opt::Number(n) = number {
                numbers.push(n.to_u8_saturating());
            }
        }
        super::targets::required::narrow_numbers(s, t, c, &mut numbers)?;
        list = Default::default();
        for n in numbers {
            list.push(Opt::Number(L::Count::from(n)))?;
        }
    }
    let count = Prompt::new(Purpose::Target)
        .most(u16::from(up_to))
        .part(vellum_card::Part::Count);
    Ok(Decision::options(
        c.player,
        DecisionKind::TargetCount,
        list,
        count,
    ))
}

/// The next division needing a choice, searching target specs in announcement order.
#[cold]
#[inline(never)]
pub(super) fn first<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    entry: &StackEntry<L>,
    start: usize,
) -> Result<Option<CastStep<L>>, Full> {
    let targets = entry.targets.as_slice();
    for (place, target) in placed(targets).skip(start) {
        let index = place.index();
        let spec = target.spec();
        if index > 0 && targets[index - 1].spec() == spec {
            continue;
        }
        let Some((_, total)) = division(state, table, entry, spec) else {
            continue;
        };
        let most = total_of(state, table, entry, total)?;
        if matches!(total, DividedTotal::UpTo(_)) {
            let len = group(entry, place).len() as u64;
            if most.to_u64() > len {
                return Ok(Some(CastStep::DivideTotal { place, most }));
            }
            continue;
        }
        if let Some(step) = for_group(entry, place, most)? {
            return Ok(Some(step));
        }
    }
    Ok(None)
}

/// Records a share, then asks for the next one that is not forced (see CR 601.2d).
#[cold]
pub(super) fn announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    place: TargetPlace,
    remaining: L::Count,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let Some(Opt::Number(share)) = option else {
        unreachable!("a divided share");
    };
    s.announce_share(place, share)?;
    let Some(step) = next(s, t, top(s), place, remaining - share)? else {
        return finish_announcing(s, t, sink, c);
    };
    c.step = step;
    advance(s, t, sink, c)
}

/// Records the total chosen for the group of targets at `place` (see CR 601.2d), then asks for
/// its shares. The total is kept as the last target's share, which no question asks for.
#[cold]
pub(super) fn total_chosen<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    place: TargetPlace,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let Some(Opt::Number(total)) = option else {
        unreachable!("a chosen total");
    };
    let entry = top(s);
    let len = group(entry, place).len();
    let (last, _) = placed(entry.targets.as_slice())
        .nth(place.index() + len - 1)
        .expect("the last target of the group");
    s.announce_share(last, total)?;
    let step = match for_group(top(s), place, total)? {
        Some(step) => Some(step),
        None => first(s, t, top(s), place.index() + len)?,
    };
    let Some(step) = step else {
        return finish_announcing(s, t, sink, c);
    };
    c.step = step;
    advance(s, t, sink, c)
}

/// Asks for the total divided among the group of targets at `place`: at least one for each, and
/// no more than `most`.
#[cold]
pub(super) fn total_decision<L: Layout>(
    entry: &StackEntry<L>,
    player: Seat,
    place: TargetPlace,
    most: L::Count,
) -> Result<Decision<L>, Full> {
    let mut options: L::Queue<_, { crate::decision::OPTIONS }> = Default::default();
    let mut total = group(entry, place).len() as u64;
    while total <= most.to_u64() {
        options.push(Opt::Number(
            L::Count::try_from_u64(total).ok_or(Full::here())?,
        ))?;
        total += 1;
    }
    let about = group(entry, place)
        .iter()
        .filter_map(|target| target.as_object())
        .map(|r| r.slot)
        .collect();
    let limit = u16::try_from(most.to_u64()).unwrap_or(u16::MAX);
    let prompt = Prompt::new(Purpose::ChooseNumber).most(limit);
    Ok(Decision::options(player, DecisionKind::Mode, options, prompt).about(about))
}

/// The next share of this group, or the first share of a later group if this one is forced.
fn next<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    entry: &StackEntry<L>,
    place: TargetPlace,
    remaining: L::Count,
) -> Result<Option<CastStep<L>>, Full> {
    let spec = entry.targets.as_slice()[place.index()].spec();
    let mut later = placed(entry.targets.as_slice()).skip(place.index() + 1);
    let Some((next, target)) = later.next() else {
        return Ok(None);
    };
    if target.spec() != spec {
        return first(state, table, entry, next.index());
    }
    if let Some(step) = for_group(entry, next, remaining)? {
        return Ok(Some(step));
    }
    let Some((next_group, _)) = later.find(|(_, target)| target.spec() != spec) else {
        return Ok(None);
    };
    first(state, table, entry, next_group.index())
}

fn for_group<L: Layout>(
    entry: &StackEntry<L>,
    place: TargetPlace,
    remaining: L::Count,
) -> Result<Option<CastStep<L>>, Full> {
    let others = group(entry, place).len() - 1;
    let others_count = L::Count::try_from_u64(others as u64).ok_or(Full::here())?;
    let most = remaining - others_count;
    Ok(
        (others != 0 && most > L::Count::ONE).then_some(CastStep::Divide {
            place,
            remaining,
            most,
        }),
    )
}

fn group<L: Layout>(entry: &StackEntry<L>, place: TargetPlace) -> &[Target<L>] {
    let targets = &entry.targets.as_slice()[place.index()..];
    let len = targets
        .iter()
        .take_while(|target| target.spec() == targets[0].spec())
        .count();
    &targets[..len]
}

#[cold]
pub(super) fn decision<L: Layout>(
    state: &State<L>,
    table: &GameTable,
    entry: &StackEntry<L>,
    player: Seat,
    place: TargetPlace,
    remaining: L::Count,
    most: L::Count,
) -> Result<Decision<L>, Full> {
    let mut options: L::Queue<_, { crate::decision::OPTIONS }> = Default::default();
    let mut share = 1_u64;
    let limit = most.to_u64();
    while share <= limit {
        options.push(Opt::Number(
            L::Count::try_from_u64(share).ok_or(Full::here())?,
        ))?;
        share += 1;
    }
    let about = group(entry, place)
        .iter()
        .filter_map(|target| target.as_object())
        .map(|r| r.slot)
        .collect();
    let spec = entry.targets.as_slice()[place.index()].spec();
    let purpose =
        division(state, table, entry, spec).map_or(Purpose::DivideDamage, |(purpose, _)| purpose);
    let count = u16::try_from(remaining.to_u64()).unwrap_or(u16::MAX);
    let prompt = Prompt::new(purpose).count(count).most(count);
    Ok(Decision::options(player, DecisionKind::ChooseObject, options, prompt).about(about))
}
