//! What the targets an activated ability may choose add to what it costs, before they are
//! chosen, as "Abilities your opponents activate that target a Merfolk you control cost {2} more
//! to activate." does.
//!
//! Implements: none. Finds the least an activation's targets can add to its cost, and the most they
//! can take off it.

use vellum_card::{Modal, ModeIx, ModePicks};
use vellum_kernel::UnsignedNumber as _;

use crate::card::{Ability, SpecIx, TargetSpec};
use crate::continuous::ability_cost::{
    aimed_increase, aimed_reduction, any_aimed_increase, may_be_aimed,
};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{Casting, StackEntry, State};
use crate::table::GameTable;

use super::super::costs::Payability;
use super::super::steps::target_spec;
use super::Itself;

/// The least generic mana that increases read from the targets add to activating `ability` of
/// the object in `slot`, over the legal choices of its required targets: what each spec adds at
/// least, the most of them, and for a modal ability that of its cheapest mode. 0, and no search,
/// in a game whose cards make no such increase.
#[cold]
#[inline(never)]
pub(in crate::casting) fn least_increase<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
) -> u32 {
    if !any_aimed_increase(t) {
        return 0;
    }
    let of = |specs| least_of_specs(s, t, player, slot, ability, specs);
    match ability.modes() {
        Some(modal) => (modal.modes.iter())
            .map(|mode| of(mode.targets))
            .min()
            .unwrap_or(0),
        None => of(ability.targets()),
    }
}

/// [`least_increase`] of the targets `specs` of `ability`.
fn least_of_specs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    specs: &[TargetSpec],
) -> u32 {
    let source = Some(s.object_ref(slot));
    let words = s.words_of(slot);
    let increase = |spec: &TargetSpec| {
        let needed = usize::try_from(spec.required_at(0)).unwrap_or(usize::MAX);
        if needed == 0 {
            return 0;
        }
        let set =
            super::candidates_through(s, t, spec, player, Itself::default(), 0, source, words);
        // A player or an ability on the stack is no permanent, so it adds nothing.
        if !set.players.is_empty() || set.abilities != 0 {
            return 0;
        }
        let mut increases: Vec<u32> = (set.objects.sorted(|slot| slot).into_iter())
            .map(|target| aimed_increase(s, t, player, slot, ability, &[target]))
            .collect();
        increases.sort_unstable();
        increases.get(needed - 1).copied().unwrap_or(0)
    };
    specs.iter().map(increase).max().unwrap_or(0)
}

/// The most generic mana that reductions read from the targets take off activating `ability` of the
/// object in `slot`, over what it may target: with one of the legal targets of any of its
/// instances of the word "target", or of any mode's. 0, and no search, for an ability whose
/// targets change nothing. `x` is the value of its X, which its targets may be compared with or
/// counted by.
#[cold]
#[inline(never)]
pub(in crate::casting) fn most_reduction<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    x: u64,
) -> u32 {
    let of = |specs: &[TargetSpec]| most_of_specs(s, t, player, (slot, ability, x), specs, &[]);
    match ability.targets_or_modes() {
        Ok(specs) => of(specs),
        Err(modal) => (modal.modes.iter())
            .map(|mode| of(mode.targets))
            .max()
            .unwrap_or(0),
    }
}

/// [`most_reduction`] of `chosen`, the objects that are targets already, with at most one more
/// target, of `specs`, for an activation of the ability of the object in a slot with some X.
fn most_of_specs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, ability, x): (L::Slot, &Ability, u64),
    specs: &[TargetSpec],
    chosen: &[L::Slot],
) -> u32 {
    if !may_be_aimed(t, ability) {
        return 0;
    }
    let source = Some(s.object_ref(slot));
    let words = s.words_of(slot);
    let mut most = aimed_reduction(s, t, player, slot, ability, chosen);
    let mut targets = chosen.to_vec();
    let up_to = u8::try_from(x).unwrap_or(u8::MAX);
    for spec in specs.iter().filter(|spec| spec.most(up_to, 0) > 0) {
        let set =
            super::candidates_through(s, t, spec, player, Itself::default(), x, source, words);
        for target in set.objects.sorted(|slot| slot) {
            targets.push(target);
            most = most.max(aimed_reduction(s, t, player, slot, ability, &targets));
            targets.pop();
        }
    }
    most
}

/// The most generic mana that the objects `chosen` and the targets the activation on top of the
/// stack has still to choose from the instance of "target" at `from` on take off it, with `x` as its
/// X.
#[cold]
#[inline(never)]
pub(in crate::casting) fn reduction_to_come<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    entry: &StackEntry<L>,
    from: SpecIx,
    chosen: &[L::Slot],
    x: u64,
) -> u32 {
    if !(entry.ability_in(t)).is_some_and(|ability| may_be_aimed(t, ability)) {
        return 0;
    }
    let (Some(ability), Some(source)) = (entry.ability_in(t), entry.source()) else {
        return 0;
    };
    let mut specs = Vec::new();
    let mut at = from;
    while let Some(spec) = target_spec(s, t, entry, at) {
        specs.push(*spec);
        at = at.next();
    }
    most_of_specs(s, t, player, (source.slot, ability, x), &specs, chosen)
}

/// Whether the player can pay for the activation on top of the stack with no target for the
/// instance of "target" that `c` asks about, as the targets chosen before it and those still to
/// come may lower the cost. "Up to one target" may otherwise leave out the only target that makes
/// the cost payable.
#[cold]
#[inline(never)]
pub(in crate::casting) fn payable_without<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> Result<bool, Full> {
    if !(entry.ability_in(t)).is_some_and(|ability| may_be_aimed(t, ability)) {
        return Ok(true);
    }
    let chosen = chosen_objects(entry);
    let less = reduction_to_come(
        s,
        t,
        c.player,
        entry,
        c.spec.next(),
        &chosen,
        entry.x.to_u64(),
    );
    let cost = super::super::costs::total_cost(s, t, entry, c)?;
    let cost = super::costs::raised(cost, -i64::from(less));
    Payability::of(s, t, entry).covers(s, t, c, entry, cost)
}

/// The objects that `entry` targets.
pub(in crate::casting) fn chosen_objects<L: Layout>(entry: &StackEntry<L>) -> Vec<L::Slot> {
    (entry.targets.iter())
        .filter_map(|target| target.as_object())
        .map(|target| target.slot)
        .collect()
}

/// Whether the caster can pay the activation on top of the stack with the modes `picks`, once
/// the least that their targets can add is added and the most that they can take off is taken off.
#[cold]
#[inline(never)]
pub(in crate::casting) fn picked_modes_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    modal: &Modal,
    picks: ModePicks,
) -> Result<bool, Full> {
    let (Some(ability), Some(source)) = (entry.ability_in(t), entry.source()) else {
        return Ok(true);
    };
    let more = (0u8..)
        .zip(modal.modes)
        .filter(|&(i, _)| picks.count(ModeIx::new(i)) > 0)
        .map(|(_, mode)| least_of_specs(s, t, c.player, source.slot, ability, mode.targets))
        .max()
        .unwrap_or(0);
    let c = &super::super::costs::with_aimed_increase(s, t, c, more)?;
    let less = (0u8..)
        .zip(modal.modes)
        .filter(|&(i, _)| picks.count(ModeIx::new(i)) > 0)
        .map(|(_, mode)| {
            most_of_specs(
                s,
                t,
                c.player,
                (source.slot, ability, entry.x.to_u64()),
                mode.targets,
                &[],
            )
        })
        .max()
        .unwrap_or(0);
    let cost = super::super::costs::total_cost(s, t, entry, c)?;
    let cost = super::costs::raised(cost, -i64::from(less));
    Payability::of(s, t, entry).covers(s, t, c, entry, cost)
}
