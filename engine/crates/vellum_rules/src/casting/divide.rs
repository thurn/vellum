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

use vellum_card::{Amount, Behavior, DividedTotal, Effect, Prompt, Purpose, SpecIx};

use crate::decision::{Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number, Queue, UnsignedNumber};
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, StackEntry, State, Target, TargetPlace, placed};
use crate::table::{Capability, GameTable};

use super::steps::{advance, finish_announcing, top};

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

/// Whether `spec` divides X among its targets, so at least one target must be chosen whenever
/// X is positive (see CR 601.2d).
pub(super) fn target_count_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    spec: &vellum_card::TargetSpec,
    candidates: u64,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    // "Up to X" reads the X announced, "up to that many" the number carried (see CR 601.2c).
    let carried = (spec.up_to_carried.then(|| entry.info()).flatten())
        .map_or(0, |i| i.amount.to_u8_saturating());
    let up_to = spec.most(entry.x.to_u8_saturating(), carried);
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
    let min = if spec.up_to_x && matches!(division(s, t, entry, c.spec), Some((_, DividedTotal::X)))
    {
        1.min(most)
    } else {
        spec.minimum
    };
    // A strive spell offers only the numbers of targets whose total cost is payable.
    if t.can(Capability::SelfCostReduction) && most > min {
        most = super::strive::payable_most(s, t, entry, c, min, most)?;
    }
    let mut list: L::Queue<Opt<L>, { crate::decision::OPTIONS }> = Default::default();
    for n in min..=most {
        list.push(Opt::Number(L::Count::from(n)))?;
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
        let total = match total {
            DividedTotal::Fixed(n) => L::Count::from(n),
            DividedTotal::X => entry.x,
        };
        if let Some(step) = for_group(entry, place, total)? {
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
