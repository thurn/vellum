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
use crate::bitboard::Bitboard;
use crate::filter;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{StackEntry, State, TargetPlace, placed};

use super::TargetSet;

/// Whether `spec` restricts a target by the targets before it.
#[inline]
pub(in crate::casting) const fn restricts(spec: &TargetSpec) -> bool {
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
    left: u8,
    set: &mut TargetSet<L>,
) {
    let chosen = placed(entry.targets.as_slice())
        .any(|(place, target)| Some(place) != except && target.spec() == ix);
    // The first target comes from a graveyard that holds as many as were announced.
    if spec.same_owner && !chosen && left > 1 {
        let all = set.objects;
        set.objects = all.filter(|slot| owned_by(s, all, s.object(slot).owner()) >= left.into());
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

/// "That opponent controls": the permanents of `objects` an opponent of `you` controls, as a
/// "for each opponent" spec may choose and as it is checked again on resolution (see
/// CR 608.2b).
#[cold]
#[inline(never)]
pub(super) fn opponents<L: Layout>(
    s: &State<L>,
    objects: Bitboard<L::Slot>,
    you: Seat,
) -> Bitboard<L::Slot> {
    objects.filter(|slot| filter::is_for(&Players::EachOpponent, s.controller(slot), you))
}

/// How many of `objects` `owner` owns.
fn owned_by<L: Layout>(s: &State<L>, objects: Bitboard<L::Slot>, owner: Option<Seat>) -> u32 {
    objects
        .filter(|slot| s.object(slot).owner() == owner)
        .count()
}

/// The most targets a restricted spec can choose from `set`: one for each opponent who
/// controls a candidate, or for "from a single graveyard" the most one graveyard holds.
#[cold]
#[inline(never)]
pub(in crate::casting) fn most<L: Layout>(
    s: &State<L>,
    spec: &TargetSpec,
    set: TargetSet<L>,
) -> u64 {
    if spec.same_owner {
        let most = (set.objects.sorted(|slot| slot).into_iter())
            .map(|slot| owned_by(s, set.objects, s.object(slot).owner()))
            .max();
        return most.unwrap_or(0).into();
    }
    let mut controllers = PlayerSet::NOBODY;
    for slot in set.objects.sorted(|slot| slot) {
        controllers.insert(s.controller(slot));
    }
    u64::from(controllers.count())
}
