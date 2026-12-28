//! Targets that must differ from each other in a quality ([`TargetSpec::different`]), as "up to
//! six target creature cards with different names" says. Such a restriction is part of what
//! makes a target legal, so it is applied to each target as it is chosen (see [CR 601.2c]) and
//! again as the spell or ability resolves (see [CR 608.2b]).
//!
//! "Up to one target nonland card of each card type" is the same kind of restriction, of all the
//! targets at once: each takes one of its card types, and no two take the same.
//!
//! Everything here is out of line and runs only for a spec with such a quality.
//!
//! Implements: none. Applies the parent module's rules to one kind of restriction.
//!
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
//! [`TargetSpec::different`]: vellum_card::TargetSpec::different

use vellum_card::{DistinctTypes, Quality, SpecIx};

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{ObjectRef, StackEntry, State, Target, TargetPlace, placed};
use crate::table::GameTable;

use super::TargetSet;

/// Whether the objects in `a` and `b` differ in `quality`. Of names (see [CR 201.2b]): "Those
/// objects have different names only if each of them has at least one name and no two objects
/// in that group have a name in common." So an object with no name differs from none.
///
/// [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
pub(crate) fn differ<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    quality: Quality,
    a: L::Slot,
    b: L::Slot,
) -> bool {
    match quality {
        Quality::Name => {
            let (a, b) = (s.copiable(a), s.copiable(b));
            let named = !a.name(t).is_empty() && !b.name(t).is_empty();
            named && !(a.names(t).into_iter().flatten()).any(|name| b.has_name(t, name))
        }
        Quality::Power => s.power(t, a) != s.power(t, b),
        Quality::ManaValue => s.mana_value(t, a) != s.mana_value(t, b),
        Quality::Controller => s.controller(a) != s.controller(b),
        Quality::CardType
        | Quality::PermanentType
        | Quality::CreatureType
        | Quality::BasicLandType
        | Quality::Color
        | Quality::CounterKind
        | Quality::ColorPair
        | Quality::ManaCost
        | Quality::PlaneswalkerType => {
            unreachable!("the definition check refuses a quality with several values")
        }
    }
}

/// Takes out of `set` the objects that don't differ from every target `entry` already has for
/// the spec at `spec`, leaving aside the target at `except`, which is being replaced.
#[cold]
#[inline(never)]
pub(super) fn narrow<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: SpecIx,
    except: Option<TargetPlace>,
    quality: Quality,
    set: &mut TargetSet<L>,
) {
    if quality == Quality::CardType {
        let mut taken = DistinctTypes::default();
        for (place, target) in placed(entry.targets.as_slice()) {
            if Some(place) != except
                && target.spec() == spec
                && let Some(object) = target.as_object().filter(|&object| s.is_current(object))
            {
                taken.try_add(s.types(t, object.slot));
            }
        }
        set.objects = (set.objects).filter(|slot| taken.accepts(s.types(t, slot)));
        return;
    }
    for (place, target) in placed(entry.targets.as_slice()) {
        if Some(place) == except || target.spec() != spec {
            continue;
        }
        if quality == Quality::Controller {
            let theirs = target
                .as_object()
                .and_then(|object| last_controller(s, object));
            set.objects = (set.objects).filter(|slot| Some(s.controller(slot)) != theirs);
        } else if let Some(object) = target.as_object().filter(|&object| s.is_current(object)) {
            set.objects = (set.objects).filter(|slot| differ(s, t, quality, slot, object.slot));
        }
    }
    if quality == Quality::Controller {
        need_two_controllers(s, t, entry, spec, except, set);
    }
}

/// Before the first of two or more targets controlled by different players is chosen, leaves
/// nothing to choose from where one player controls everything in `set`: no second target
/// could follow.
#[cold]
#[inline(never)]
fn need_two_controllers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: SpecIx,
    except: Option<TargetPlace>,
    set: &mut TargetSet<L>,
) {
    let chosen = placed(entry.targets.as_slice())
        .any(|(place, target)| Some(place) != except && target.spec() == spec);
    let several = !chosen
        && crate::casting::target_spec(s, t, entry, spec).is_some_and(|spec| spec.required() >= 2);
    if !several {
        return;
    }
    if let Some(first) = set.objects.min(|slot| slot) {
        let first = s.controller(first);
        if !set.objects.any(|slot| s.controller(slot) != first) {
            set.objects = Bitboard::EMPTY;
        }
    }
}

/// The most targets that can be chosen together from `set`. Taking any object leaves out only
/// those that don't differ from it, so choosing them in turn finds the most.
#[cold]
#[inline(never)]
pub(in crate::casting) fn most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    set: TargetSet<L>,
    quality: Quality,
) -> u64 {
    let mut left: Bitboard<L::Slot> = set.objects;
    if quality == Quality::CardType {
        // An object that no type is left for now has none later, so each is tried once.
        let none = (DistinctTypes::default(), 0);
        let (_, found) = left.fold(none, |(mut taken, found), slot| {
            let fits = taken.try_add(s.types(t, slot));
            (taken, found + u64::from(fits))
        });
        return found;
    }
    // An object that doesn't differ from itself has no name, and is only ever alone.
    let mut found = 0;
    while let Some(slot) = left.min(|slot| slot) {
        left.remove(slot);
        left = left.filter(|other| differ(s, t, quality, slot, other));
        found += 1;
    }
    found
}

/// Whether `target`, checked as `entry` resolves, still differs from every other target of the
/// same spec that is where it was. Two that no longer differ are both illegal, because neither
/// is one of a set of targets that differ.
#[cold]
#[inline(never)]
pub(super) fn still_differs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    target: Target<L>,
    quality: Quality,
) -> bool {
    let Some(object) = target.as_object() else {
        return true;
    };
    if quality == Quality::Controller {
        return controlled_apart(s, entry, target, object);
    }
    if quality == Quality::CardType {
        // The others take their types first, so the target is legal if one is left for it.
        let mut taken = DistinctTypes::default();
        for other in (entry.targets.iter())
            .filter(|other| other.spec() == target.spec())
            .filter_map(|other| other.as_object())
            .filter(|&other| other != object && s.is_current(other))
        {
            taken.try_add(s.types(t, other.slot));
        }
        return taken.accepts(s.types(t, object.slot));
    }
    (entry.targets.iter())
        .filter(|other| other.spec() == target.spec())
        .filter_map(|other| other.as_object())
        .filter(|&other| other != object && s.is_current(other))
        .all(|other| differ(s, t, quality, object.slot, other.slot))
}

/// [`still_differs`] for controllers. A target that has left is compared by its controller as it
/// last was (see [CR 608.2h]): Run Away Together's ruling is "If the illegal target has left the
/// battlefield, use its last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
fn controlled_apart<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    target: Target<L>,
    object: ObjectRef<L>,
) -> bool {
    let controller = s.controller(object.slot);
    (entry.targets.iter())
        .filter(|other| other.spec() == target.spec())
        .filter_map(|other| other.as_object())
        .filter(|&other| other != object)
        .all(|other| last_controller(s, other) != Some(controller))
}

/// The player who controls the target `object`, or who did as it was last on the battlefield if
/// it has left or phased out (see [CR 702.26b]): "If a permanent phases out, its status changes to
/// “phased out.” Except for rules and effects that specifically mention phased-out permanents, a
/// phased-out permanent is treated as though it does not exist."
///
/// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
fn last_controller<L: Layout>(s: &State<L>, object: ObjectRef<L>) -> Option<Seat> {
    if s.is_current(object) {
        let phased_out = s.phased_out_under(object.slot);
        Some(phased_out.unwrap_or_else(|| s.controller(object.slot)))
    } else {
        s.last_known(object).map(|row| row.derived.controller)
    }
}
