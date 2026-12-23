//! Targets that one instance of the word "target" restricts by who has the targets before
//! them: "up to two target cards from a single graveyard" ([`TargetSpec::same_owner`]) and
//! "for each opponent, up to one target ... that opponent controls"
//! ([`TargetSpec::per_opponent`]). Each is part of what makes a target legal, so it is applied
//! as each target is chosen (see [CR 601.2c]).
//!
//! Everything here is out of line and runs only for a spec with such a restriction.
//!
//! Implements: none. Applies the parent module's rules to one kind of restriction.
//!
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
//! [`TargetSpec::same_owner`]: vellum_card::TargetSpec::same_owner
//! [`TargetSpec::per_opponent`]: vellum_card::TargetSpec::per_opponent

use vellum_card::{Players, SpecIx, TargetSpec};

use crate::PlayerSet;
use crate::filter;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{StackEntry, State, TargetPlace, placed};

use super::TargetSet;

/// Whether `spec` restricts a target by the targets before it.
#[inline]
pub(super) const fn restricts(spec: &TargetSpec) -> bool {
    spec.same_owner || spec.per_opponent
}

/// Takes out of `set` what can't join the targets `entry` already has for the spec at `ix`,
/// leaving aside the target at `except`, which is being replaced. A graveyard holds its
/// owner's cards, and "that opponent controls" leaves only permanents of an opponent who has no
/// target yet.
#[cold]
#[inline(never)]
pub(super) fn narrow<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    ix: SpecIx,
    except: Option<TargetPlace>,
    set: &mut TargetSet<L>,
) {
    let you = entry.controller();
    if spec.per_opponent {
        set.objects = set.objects.filter(|slot| {
            filter::is_for(&Players::EachOpponent, s.controller(slot), you)
        });
    }
    for (place, target) in placed(entry.targets.as_slice()) {
        if Some(place) == except || target.spec() != ix {
            continue;
        }
        let Some(object) = target.as_object().filter(|&object| s.is_current(object)) else {
            continue;
        };
        if spec.same_owner {
            let owner = s.object(object.slot).owner();
            set.objects = set.objects.filter(|slot| s.object(slot).owner() == owner);
        }
        if spec.per_opponent {
            let theirs: Seat = s.controller(object.slot);
            set.objects = set.objects.filter(|slot| s.controller(slot) != theirs);
        }
    }
}

/// The most targets a "for each opponent" spec can choose from `set`: one for each opponent
/// who controls a candidate.
#[cold]
#[inline(never)]
pub(in crate::casting) fn most<L: Layout>(s: &State<L>, you: Seat, set: TargetSet<L>) -> u64 {
    let mut controllers = PlayerSet::NOBODY;
    for slot in set.objects.sorted(|slot| slot) {
        let controller = s.controller(slot);
        if filter::is_for(&Players::EachOpponent, controller, you) {
            controllers.insert(controller);
        }
    }
    u64::from(controllers.count())
}
