//! Which targets can stand beside each other as [`super::completion`] tries a choice of all of a
//! spell's targets: what [`super::restricted`], [`super::different`] and [`super::together`] ask
//! of the targets already announced, asked here of targets that are only tried.
//!
//! Implements: none. Applies the parent module's restrictions to a trial choice of targets.

use vellum_card::{PerPlayer, Quality, SpecIx, TargetSpec, Types};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Target};
use crate::table::GameTable;

use super::{TargetSet, different, restricted, together};

/// What the restrictions read of a target. Two targets with the same key are restricted alike.
#[derive(PartialEq, Eq)]
pub(super) struct Key<L: Layout> {
    owner: Option<Seat>,
    controller: Option<Seat>,
    host: Option<L::Slot>,
    /// The target itself, where a permanent attached to it may be a target too.
    itself: Option<L::Slot>,
    /// Its card types, where a later target must share one with it.
    types: Types,
    /// Its mana value, where a later target's is compared with it.
    mana_value: Option<u64>,
}

impl<L: Layout> Key<L> {
    /// `compared` is the game's table where a spec compares card types or mana values, and None
    /// where none does.
    pub(super) fn of(
        s: &State<L>,
        target: Target<L>,
        hosts: bool,
        compared: Option<&GameTable>,
    ) -> Self {
        let object = target.as_object().map(|object| object.slot);
        Self {
            owner: owner(s, target),
            controller: controller(s, target),
            host: object.and_then(|slot| s.object(slot).attached_to()),
            itself: object.filter(|_| hosts),
            types: (compared.zip(object)).map_or(Types::NONE, |(t, slot)| s.types(t, slot)),
            mana_value: (compared.zip(object)).map(|(t, slot)| s.mana_value(t, slot)),
        }
    }
}

/// The player `target` is, or who owns it.
fn owner<L: Layout>(s: &State<L>, target: Target<L>) -> Option<Seat> {
    (target.as_player()).or_else(|| s.object(target.as_object()?.slot).owner())
}

/// The player `target` is, or who controls it. A card in a shared graveyard has no controller
/// and no owner.
///
/// See CR 108.4: "A card doesn't have a controller unless that card represents a permanent or
/// spell; in those cases, its controller is determined by the rules for permanents or spells."
fn controller<L: Layout>(s: &State<L>, target: Target<L>) -> Option<Seat> {
    (target.as_player()).or_else(|| s.controller_or_owner(target.as_object()?.slot))
}

/// Whether [`stands`] can refuse a target of `spec`.
pub(super) fn restricts(spec: &TargetSpec) -> bool {
    restricted::restricts(spec) || by_controller(spec.sharing) || by_controller(spec.different)
}

fn by_controller(quality: Option<Quality>) -> bool {
    quality == Some(Quality::Controller)
}

/// Whether `spec` takes at most one target of each player's.
pub(super) fn one_each(spec: &TargetSpec) -> bool {
    spec.per != PerPlayer::No || by_controller(spec.different)
}

/// Whether `target` can be chosen for `spec`, the spec at `ix` of an ability or mode whose first
/// spec is at `start`, beside the targets `chosen` for it and for the specs before it.
pub(super) fn stands<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    (ix, start): (SpecIx, usize),
    target: Target<L>,
    chosen: &[Target<L>],
) -> bool {
    let own = || chosen.iter().filter(|other| other.spec() == ix);
    let of = |of: u8| {
        (chosen.iter().copied()).find(|other| other.spec().index() == start + usize::from(of))
    };
    let controller_of = |target| controller(s, target);
    (!spec.same_owner || own().all(|&other| owner(s, other) == owner(s, target)))
        && (!one_each(spec)
            || own().all(|&other| {
                controller_of(other)
                    .zip(controller_of(target))
                    .is_none_or(|(a, b)| a != b)
            }))
        && (!by_controller(spec.sharing)
            || own().all(|&other| controller_of(other) == controller_of(target)))
        && spec
            .owned_by_target
            .or(spec.owned_by_controller_of_target)
            .is_none_or(|n| {
                of(n).is_some_and(|other| {
                    other.as_player().or_else(|| controller_of(other)) == owner(s, target)
                })
            })
        && spec.attached_to_target.is_none_or(|n| {
            let host = of(n).and_then(Target::as_object).map(|host| host.slot);
            let attached = |slot| s.object(slot).attached_to();
            host.is_some() && target.as_object().and_then(|object| attached(object.slot)) == host
        })
        && spec
            .controlled_by_target
            .and_then(of)
            .is_none_or(|other| controller_of(other) == controller_of(target))
        && spec.controlled_by_opponent_of_target.is_none_or(|n| {
            let player = of(n).and_then(Target::as_player);
            player
                .zip(controller_of(target))
                .is_none_or(|(player, theirs)| s.opponents_of(player).contains(theirs))
        })
        && spec.shares_card_type_with.is_none_or(|n| {
            let types = |target: Target<L>| target.as_object().map(|r| s.types(t, r.slot));
            (of(n).and_then(types).zip(types(target))).is_some_and(|(a, b)| a.intersects(b))
        })
        && spec.at_most_target.is_none_or(|(stat, n)| {
            let value =
                |target: Target<L>| target.as_object().map(|r| s.filter_stat(t, r.slot, stat));
            (of(n).and_then(value).zip(value(target))).is_some_and(|(most, own)| own <= most)
        })
        && spec.blocked_this_turn_by_target.is_none_or(|n| {
            let slot = |target: Target<L>| target.as_object().map(|object| object.slot);
            (of(n).and_then(slot).zip(slot(target)))
                .is_some_and(|(blocker, own)| restricted::blocked(s, blocker, own))
        })
}

/// The most targets of `spec` that can be chosen together from `set`, with `x` announced.
#[cold]
#[inline(never)]
pub(super) fn most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    x: u64,
    set: TargetSet<L>,
) -> u64 {
    let mut most = set.count(s);
    if let Some(quality) = spec.different {
        most = most.min(different::most(s, t, set, quality));
    }
    if let Some(quality) = spec.sharing {
        most = most.min(together::most_sharing(s, t, quality, set.objects));
    }
    if spec.no_shared_type && !super::unshared::any_pair(s, t, set.objects) {
        most = most.min(1);
    }
    if let Some(stat) = spec.same_value {
        most = most.min(together::most_equal(s, t, stat, set.objects));
    }
    if let Some((stat, amount)) = spec.total {
        let limit = together::limit(x, None, amount);
        most = most.min(together::most_within(s, t, limit, stat, set.objects));
    }
    most
}
