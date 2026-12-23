//! Targets that must differ from each other in a quality ([`TargetSpec::different`]), as "up to
//! six target creature cards with different names" says. Such a restriction is part of what
//! makes a target legal, so it is applied to each target as it is chosen (see [CR 601.2c]) and
//! again as the spell or ability resolves (see [CR 608.2b]).
//!
//! Everything here is out of line and runs only for a spec with such a quality.
//!
//! Implements: none. Applies the parent module's rules to one kind of restriction.
//!
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
//! [`TargetSpec::different`]: vellum_card::TargetSpec::different

use vellum_card::{Quality, SpecIx};

use crate::bitboard::Bitboard;
use crate::layout::{Layout, Queue as _};
use crate::state::{StackEntry, State, Target, TargetPlace, placed};
use crate::table::GameTable;

use super::TargetSet;

/// Whether the objects in `a` and `b` differ in `quality`. Of names (see [CR 201.2b]): "Those
/// objects have different names only if each of them has at least one name and no two objects
/// in that group have a name in common." So an object with no name differs from none.
///
/// [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
fn differ<L: Layout>(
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
        Quality::CardType
        | Quality::CreatureType
        | Quality::BasicLandType
        | Quality::Color
        | Quality::CounterKind => {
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
    for (place, target) in placed(entry.targets.as_slice()) {
        if Some(place) == except || target.spec() != spec {
            continue;
        }
        if let Some(object) = target.as_object().filter(|&object| s.is_current(object)) {
            set.objects = (set.objects).filter(|slot| differ(s, t, quality, slot, object.slot));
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
    (entry.targets.iter())
        .filter(|other| other.spec() == target.spec())
        .filter_map(|other| other.as_object())
        .filter(|&other| other != object && s.is_current(other))
        .all(|other| differ(s, t, quality, object.slot, other.slot))
}
