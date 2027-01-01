//! A target that follows an earlier one: "target creature that player controls", "another target
//! creature that shares a card type with it". The earlier one is offered only what leaves the later
//! one a choice, and a change of target keeps the later one legal (see [CR 115.7a]).
//!
//! Implements: none. Applies the parent module's restrictions across two specs.
//!
//! [CR 115.7a]: https://yawgatog.com/resources/magic-rules/#R1157a
//! [`TargetSpec::follows`]: vellum_card::TargetSpec::follows

use vellum_card::{SpecIx, TargetSpec, Types};

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{StackEntry, State, TargetPlace, placed};
use crate::table::GameTable;

use super::super::TargetSet;
use super::{blocked, controlled_as_chosen, counted};

/// Takes out of `set`, the options of the spec at `ix`, the players who control no permanent
/// for a later spec of "that player controls" ([`TargetSpec::controlled_by_target`]), and the
/// permanents that leave a later spec that follows this one ([`TargetSpec::follows`]) nothing
/// else to choose, so that the spell is never left with a target it can't choose. A later spec
/// of "up to one" may choose nothing, so it takes nobody out.
#[cold]
#[inline(never)]
pub(in crate::casting::targets) fn narrow_shared<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    specs: &[TargetSpec],
    ix: usize,
    candidates: impl Fn(&TargetSpec) -> TargetSet<L>,
    set: &mut TargetSet<L>,
) {
    for spec in specs {
        if spec.follows().map(usize::from) == Some(ix) && spec.required() > 0 {
            let others = candidates(spec).objects;
            set.objects = set.objects.filter(|slot| pairs(s, t, spec, others, slot));
            set.players = set.players.filter(|player| controls(s, others, player));
        }
    }
}

/// Whether `others` has a permanent that `player` controls.
fn controls<L: Layout>(s: &State<L>, others: Bitboard<L::Slot>, player: Seat) -> bool {
    !others
        .filter(|other| s.controller(other) == player)
        .is_empty()
}

/// Whether `player` controls at least `needed` of `others`, each token of a stack being one.
fn controls_all<L: Layout>(
    s: &State<L>,
    others: Bitboard<L::Slot>,
    player: Seat,
    needed: u64,
) -> bool {
    s.each_token(others.filter(|other| s.controller(other) == player))
        .count()
        >= needed
}

/// Whether `others`, the options of `spec`, has a permanent that `spec` can choose once the
/// spec it follows ([`TargetSpec::follows`]) has chosen `slot`: one with the same controller,
/// one that shares a card type with it, one with at most its mana value or one that it blocked this
/// turn, and a different one where it says "another target".
fn pairs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    others: Bitboard<L::Slot>,
    slot: L::Slot,
) -> bool {
    let mut same = if spec.shares_card_type_with.is_some() {
        let types = counted(s.types(t, slot), spec.shares_among);
        others.filter(|other| s.types(t, other).intersects(types))
    } else if let Some((stat, _)) = spec.at_most_target {
        let most = s.filter_stat(t, slot, stat);
        others.filter(|other| s.filter_stat(t, other, stat) <= most)
    } else if spec.blocked_this_turn_by_target.is_some() {
        others & s.blocked_this_turn_by(s.object_ref(slot))
    } else if spec.owned_by_controller_of_target.is_some() {
        others.filter(|other| s.object(other).owner() == Some(s.controller(slot)))
    } else {
        others.filter(|other| s.controller(other) == s.controller(slot))
    };
    // Another token of the stack in `slot` is another target.
    if spec.distinct {
        same = s.others(same, slot);
    }
    !same.is_empty()
}

/// Whether every spec among `specs` that follows another ([`TargetSpec::follows`]) can be chosen
/// together with that one.
#[cold]
#[inline(never)]
pub(in crate::casting::targets) fn pairable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    specs: &[TargetSpec],
    candidates: impl Fn(&TargetSpec) -> TargetSet<L>,
) -> bool {
    specs.iter().all(|spec| {
        let of = spec.follows().filter(|_| spec.required() > 0);
        of.is_none_or(|of| {
            let others = candidates(spec).objects;
            let firsts = candidates(&specs[usize::from(of)]);
            !firsts
                .objects
                .filter(|slot| pairs(s, t, spec, others, slot))
                .is_empty()
                || !firsts
                    .players
                    .filter(|player| controls(s, others, player))
                    .is_empty()
        })
    })
}

/// Takes out of `set` what can't replace the target at `place`, for the spec at `ix`, because
/// a later target could not follow it (see CR 115.7a). While "that player controls" is chosen,
/// that is a player, or the controller of a permanent, with nothing for the later spec, one of
/// `candidates`, and while something "that shares a card type with it" is, a permanent with no
/// card type of that one, or while something "with equal or lesser mana value" is, a permanent
/// with less mana value than that one. While something "attached to" it is chosen, it is every permanent but the
/// current one and those with a legal permanent of the later spec attached.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(in crate::casting::targets) fn narrow_host<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ix: SpecIx,
    place: TargetPlace,
    decided: usize,
    candidates: impl Fn(&TargetSpec) -> TargetSet<L>,
    set: &mut TargetSet<L>,
) {
    let Some(Ok(specs)) = entry
        .ability_in(t)
        .map(vellum_card::Ability::targets_or_modes)
    else {
        return;
    };
    for (i, spec) in specs.iter().enumerate() {
        // What "that player controls" chose stays theirs, unless it is still to be changed,
        // when the new first permanent's controller need only have one to offer it.
        if spec.follows().map(usize::from) == Some(ix.index()) {
            // One that has left is illegal already, whoever the first target becomes (see
            // CR 115.7d), so it holds nobody back.
            let followers = || {
                placed(entry.targets.as_slice())
                    .filter(|(_, target)| target.spec().index() == i)
                    .filter_map(|(at, target)| {
                        let object = target.as_object().filter(|&o| s.is_current(o))?;
                        Some((at, object))
                    })
            };
            let chosen = followers().find(|(at, _)| at.index() < decided);
            if let Some((_, object)) = chosen {
                if spec.shares_card_type_with.is_some() {
                    let types: Types = s.types(t, object.slot);
                    set.objects = set
                        .objects
                        .filter(|slot| s.types(t, slot).intersects(types));
                } else if let Some((stat, _)) = spec.at_most_target {
                    let least = s.filter_stat(t, object.slot, stat);
                    set.objects = set
                        .objects
                        .filter(|slot| s.filter_stat(t, slot, stat) >= least);
                } else if spec.owned_by_controller_of_target.is_some() {
                    let owner = s.object(object.slot).owner();
                    set.objects = set.objects.filter(|slot| Some(s.controller(slot)) == owner);
                } else if spec.blocked_this_turn_by_target.is_some() {
                    set.objects = set.objects.filter(|slot| blocked(s, slot, object.slot));
                } else {
                    let theirs = s.controller(object.slot);
                    set.objects = set.objects.filter(|slot| s.controller(slot) == theirs);
                    set.players = set.players.filter(|player| player == theirs);
                }
            } else if followers().next().is_some() {
                // Each of several is still to be changed, so the new player needs one for each,
                // but for those that are illegal already, which may stay so (see CR 115.7d).
                let legal = followers().filter(|&(_, object)| {
                    (spec.controlled_by_target)
                        .is_none_or(|of| controlled_as_chosen(s, entry, of, object.slot))
                });
                let needed = u64::try_from(legal.count()).unwrap_or(u64::MAX).max(1);
                let others = candidates(spec).objects;
                set.objects = set.objects.filter(|slot| {
                    pairs(s, t, spec, others, slot)
                        && (needed == 1 || controls_all(s, others, s.controller(slot), needed))
                });
                set.players = set
                    .players
                    .filter(|player| controls_all(s, others, player, needed));
            }
        }
        // A new player must still be an opponent of the controller of each permanent chosen
        // as one "their opponents control" (see CR 115.7d).
        if spec.controlled_by_opponent_of_target.map(usize::from) == Some(ix.index()) {
            for (_, target) in placed(entry.targets.as_slice()) {
                let object = target.as_object().filter(|&o| s.is_current(o));
                if let Some(object) = object.filter(|_| target.spec().index() == i) {
                    let theirs = s.controller(object.slot);
                    set.players = set
                        .players
                        .filter(|player| s.opponents_of(player).contains(theirs));
                }
            }
        }
        if spec.attached_to_target.map(usize::from) != Some(ix.index())
            || !placed(entry.targets.as_slice()).any(|(_, target)| target.spec().index() == i)
        {
            continue;
        }
        let current = entry.targets.as_slice()[place.index()].as_object();
        let mut hosts = Bitboard::EMPTY;
        for slot in candidates(spec).objects.one_per_stack().sorted(|slot| slot) {
            if let Some(host) = s.object(slot).attached_to() {
                hosts.insert(host);
            }
        }
        set.objects = set
            .objects
            .filter(|slot| hosts.contains(slot) || current.is_some_and(|c| c.slot == slot));
    }
}
