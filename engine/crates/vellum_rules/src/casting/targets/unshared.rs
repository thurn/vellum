//! Two targets "that share no creature types" ([`TargetSpec::sharing_no_creature_type`]): which
//! creatures can be a target beside another, as they are chosen, changed and checked again.
//!
//! A creature with no creature type shares none with any, not even with another token of its own
//! stack. Everything here is out of line and runs only for a spell or ability with such a spec.
//!
//! Implements: none. Applies the parent module's rules on choosing and checking targets.
//!
//! [`TargetSpec::sharing_no_creature_type`]: vellum_card::TargetSpec::sharing_no_creature_type

use vellum_kernel::filter::creature_types;
use vellum_kernel::subtypes::GameSubtypes;

use super::together::{one_in_all, types_of};
use crate::bitboard::Bitboard;
use crate::layout::{Layout, Queue as _};
use crate::state::{ObjectRef, StackEntry, State, Target, TargetPlace, placed};
use crate::table::GameTable;

/// The members of `objects` that have no creature type in common with any of `types`.
fn apart_from<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    types: &[GameSubtypes],
) -> Bitboard<L::Slot> {
    objects.filter(|slot| {
        let own = creature_types(s, t, slot);
        types.iter().all(|&other| !one_in_all(t, &[own, other]))
    })
}

/// The members of `objects` that can be a target beside the one in `slot`, that slot itself among
/// them only for another token of its stack.
fn partners<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    slot: L::Slot,
) -> Bitboard<L::Slot> {
    let mut apart = apart_from(s, t, objects, &[creature_types(s, t, slot)]);
    if s.multiplicity(slot) < 2 {
        apart.remove(slot);
    }
    apart
}

/// Whether two of `objects` share no creature type, so that the spell can be cast or the ability
/// activated.
#[cold]
#[inline(never)]
pub(super) fn any_pair<L: Layout>(s: &State<L>, t: &GameTable, objects: Bitboard<L::Slot>) -> bool {
    objects.any(|slot| !partners(s, t, objects, slot).is_empty())
}

/// The members of `objects` that may be chosen next, with `chosen` chosen before (see
/// CR 601.2c): first one that leaves another to go with it, then one that goes with that.
#[cold]
#[inline(never)]
pub(super) fn next<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    chosen: impl Iterator<Item = ObjectRef<L>>,
) -> Bitboard<L::Slot> {
    let types = types_of(s, t, chosen);
    if types.is_empty() {
        objects.filter(|slot| !partners(s, t, objects, slot).is_empty())
    } else {
        apart_from(s, t, objects, &types)
    }
}

/// The sets of `objects` that can be chosen together, with `chosen` chosen before: each pair, or
/// each one that goes with what is chosen already. They are for a prompt that takes both targets
/// at once ([`super::together::Together::sharing`]).
pub(super) fn groups<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    mut chosen: impl Iterator<Item = ObjectRef<L>>,
) -> Vec<Bitboard<L::Slot>> {
    let slots = objects.one_per_stack().sorted(|slot| slot);
    if chosen.next().is_some() {
        return slots.into_iter().map(Bitboard::single).collect();
    }
    let mut groups = Vec::new();
    for first in slots {
        for second in partners(s, t, objects, first)
            .one_per_stack()
            .sorted(|slot| slot)
        {
            if first <= second {
                let mut pair = Bitboard::single(first);
                pair.insert(second);
                groups.push(pair);
            }
        }
    }
    groups
}

/// The members of `objects` that the target at `place` of `entry` may be changed to. A target at a
/// place below `decided` has had its choice, so the new one must go with it. One above that is
/// still to be changed, so the new one needs only some creature to go with it.
#[cold]
#[inline(never)]
pub(super) fn change<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    (place, decided): (TargetPlace, usize),
    objects: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let others = || others(entry, place);
    let mut settled = others()
        .filter(|(at, _)| at.index() < decided)
        .map(|(_, object)| object)
        .peekable();
    if settled.peek().is_some() {
        return apart_from(s, t, objects, &types_of(s, t, settled));
    }
    let mut pool = objects;
    for (_, object) in others().filter(|&(_, object)| s.is_current(object)) {
        pool.insert(object.slot);
    }
    objects.filter(|slot| !partners(s, t, pool, slot).is_empty())
}

/// Whether the target at `place` of `entry` may be kept as its targets are changed one at a time:
/// not once an earlier one is a creature it shares a creature type with.
#[cold]
#[inline(never)]
pub(super) fn may_keep<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    place: TargetPlace,
) -> bool {
    let kept = entry.targets.as_slice()[place.index()].as_object();
    let own = types_of(s, t, kept.into_iter());
    others(entry, place)
        .filter(|(at, _)| at.index() < place.index())
        .all(|(_, other)| {
            let mut both = types_of(s, t, std::iter::once(other));
            both.extend(own.iter().copied());
            both.len() < 2 || !one_in_all(t, &both)
        })
}

/// Whether the two `targets` still have no creature type in common as their spell resolves, one
/// that has left read as it last existed (see CR 608.2b).
pub(super) fn still_apart<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    targets: impl Iterator<Item = ObjectRef<L>>,
) -> bool {
    let types = types_of(s, t, targets);
    types.len() < 2 || !one_in_all(t, &types)
}

/// The other targets of the spec that the one at `place` was chosen for, with their places.
fn others<L: Layout>(
    entry: &StackEntry<L>,
    place: TargetPlace,
) -> impl Iterator<Item = (TargetPlace, ObjectRef<L>)> {
    let own = entry.targets.as_slice()[place.index()].spec();
    placed(entry.targets.as_slice())
        .filter(move |&(other, target)| other != place && target.spec() == own)
        .filter_map(|(at, target)| Some((at, Target::as_object(target)?)))
}
