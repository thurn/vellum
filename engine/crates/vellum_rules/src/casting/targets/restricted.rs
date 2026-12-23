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
use crate::state::{StackEntry, State, Target, TargetPlace, placed};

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
///
/// Targets are changed one at a time, in order (see CR 707.10c). Only those at places below
/// `decided` then bind a target to their graveyard: the later ones can still follow it to
/// another, so long as that graveyard holds a card for each of them.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn narrow<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    ix: SpecIx,
    except: Option<TargetPlace>,
    decided: usize,
    left: u8,
    set: &mut TargetSet<L>,
) {
    let others = || {
        placed(entry.targets.as_slice())
            .filter(|&(place, target)| Some(place) != except && target.spec() == ix)
    };
    let current = |target: Target<L>| target.as_object().filter(|&object| s.is_current(object));
    if spec.same_owner {
        // The first target comes from a graveyard that holds as many as were announced.
        if except.is_none() {
            if others().next().is_none() && left > 1 {
                holding(s, set, left.into(), PlayerSet::NOBODY);
            }
        } else if !others().any(|(place, _)| place.index() < decided) {
            let mut theirs = PlayerSet::NOBODY;
            for object in others().filter_map(|(_, target)| current(target)) {
                if let Some(owner) = s.object(object.slot).owner() {
                    theirs.insert(owner);
                }
            }
            let all = others().count() + 1;
            holding(s, set, u32::try_from(all).unwrap_or(u32::MAX), theirs);
        }
        for (place, target) in others() {
            if except.is_none() || place.index() < decided {
                let Some(object) = current(target) else {
                    continue;
                };
                let owner = s.object(object.slot).owner();
                set.objects = set.objects.filter(|slot| s.object(slot).owner() == owner);
            }
        }
    }
    if spec.per_opponent {
        // A changed target stays with its opponent, "that opponent" (see CR 608.2b).
        let own = except
            .and_then(|at| entry.targets.as_slice()[at.index()].chosen_for())
            .filter(|&of| filter::is_for(&Players::EachOpponent, of, entry.controller()));
        if let Some(own) = own {
            set.objects = set.objects.filter(|slot| s.controller(slot) == own);
        }
        for (_, target) in others() {
            let theirs: Option<Seat> = target
                .chosen_for()
                .or_else(|| current(target).map(|object| s.controller(object.slot)));
            if let Some(theirs) = theirs {
                set.objects = set.objects.filter(|slot| s.controller(slot) != theirs);
            }
        }
    }
}

/// Leaves in `set` the cards of a graveyard that holds at least `count` of them, or whose
/// owner is one of `or`.
fn holding<L: Layout>(s: &State<L>, set: &mut TargetSet<L>, count: u32, or: PlayerSet) {
    let all = set.objects;
    set.objects = all.filter(|slot| {
        let owner = s.object(slot).owner();
        owner.is_some_and(|owner| or.contains(owner)) || owned_by(s, all, owner) >= count
    });
}

/// Whether the target at `at` of `entry` may still be kept as its new targets are chosen: not
/// once an earlier target of its spec has moved to another graveyard than its card is in.
#[cold]
#[inline(never)]
pub(crate) fn may_keep<L: Layout>(
    s: &State<L>,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    at: TargetPlace,
) -> bool {
    let owner = |target: Target<L>| {
        let object = target.as_object().filter(|&object| s.is_current(object))?;
        s.object(object.slot).owner()
    };
    let kept = entry.targets.as_slice()[at.index()];
    let Some(own) = owner(kept).filter(|_| spec.same_owner) else {
        return true;
    };
    placed(entry.targets.as_slice())
        .filter(|&(place, target)| place.index() < at.index() && target.spec() == kept.spec())
        .all(|(_, target)| owner(target).is_none_or(|earlier| earlier == own))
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
