//! Targets of one instance of the word "target" that are compared with each other: "that
//! share a creature type" ([`TargetSpec::sharing`]), "with equal toughness"
//! ([`TargetSpec::same_value`]), "that share no creature types"
//! ([`TargetSpec::sharing_no_creature_type`], [`super::unshared`]) and "with total mana value X or
//! less" ([`TargetSpec::total_at_most`]).
//!
//! A target is offered only while the targets after it can still be chosen beside it, so a
//! spell or ability is never left with a target it can't choose (see CR 601.2c). What the
//! targets have in common is asked again as the spell or ability resolves (see CR 608.2b).
//! Everything here is out of line and runs only for an ability with such a spec.
//!
//! Implements: none. Applies the parent module's rules on choosing and checking targets.

use vellum_card::{Amount, Quality, Stat, TargetSpec};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::filter::creature_types;
use vellum_kernel::subtypes::GameSubtypes;

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{
    CastStep, Casting, ObjectRef, Pending, StackEntry, State, Target, TargetPlace, placed,
};
use crate::table::GameTable;

use super::TargetSet;

/// Whether the targets of `spec` are compared with each other.
#[inline]
pub(super) const fn compared(spec: &TargetSpec) -> bool {
    spec.sharing.is_some()
        || spec.same_value.is_some()
        || spec.total.is_some()
        || spec.no_shared_type
}

/// Whether `need` of `objects` share `quality` (a creature type or a controller), so that the
/// spell can be cast or the ability activated.
#[cold]
#[inline(never)]
pub(super) fn enough_share<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    quality: Quality,
    objects: Bitboard<L::Slot>,
    need: u64,
) -> bool {
    most_sharing(s, t, quality, objects) >= need
}

/// The most of `objects` that share `quality`.
pub(super) fn most_sharing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    quality: Quality,
    objects: Bitboard<L::Slot>,
) -> u64 {
    let mut most = 0;
    each_sharing_group(s, t, quality, objects, std::iter::empty(), |group| {
        most = most.max(s.each_token(group).count());
    });
    most
}

/// Calls `found` with the members of `objects` that have the same `stat` as every one of
/// `chosen`, one value at a time.
fn each_equal_group<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    stat: Stat,
    objects: Bitboard<L::Slot>,
    chosen: impl Iterator<Item = ObjectRef<L>>,
    mut found: impl FnMut(Bitboard<L::Slot>),
) {
    let mut values: Vec<i64> = chosen
        .filter(|&object| s.is_current(object))
        .map(|object| s.filter_stat(t, object.slot, stat))
        .collect();
    let any_chosen = !values.is_empty();
    if !any_chosen {
        let slots = objects.one_per_stack().sorted(|slot| slot);
        values = (slots.into_iter())
            .map(|slot| s.filter_stat(t, slot, stat))
            .collect();
    }
    vellum_kernel::sorting::sort(&mut values);
    values.dedup();
    // Chosen targets whose values have come apart leave nothing that fits beside them.
    if any_chosen && values.len() > 1 {
        return;
    }
    for value in values {
        found(objects.filter(|slot| s.filter_stat(t, slot, stat) == value));
    }
}

/// The most of `objects` that have the same `stat`.
pub(super) fn most_equal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    stat: Stat,
    objects: Bitboard<L::Slot>,
) -> u64 {
    let mut most = 0;
    for slot in objects.one_per_stack().sorted(|slot| slot) {
        let value = s.filter_stat(t, slot, stat);
        let group = objects.filter(|other| s.filter_stat(t, other, stat) == value);
        most = most.max(s.each_token(group).count());
    }
    most
}

/// Calls `found` with the members of `objects` that share `quality` with every one of `chosen`,
/// one shared value at a time.
fn each_sharing_group<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    quality: Quality,
    objects: Bitboard<L::Slot>,
    chosen: impl Iterator<Item = ObjectRef<L>>,
    mut found: impl FnMut(Bitboard<L::Slot>),
) {
    match quality {
        Quality::CreatureType => {
            let types = types_of(s, t, chosen);
            each_group(s, t, objects, &types, found);
        }
        Quality::Controller => {
            let controllers = controllers_of(s, chosen);
            if controllers.is_empty() {
                for seat in s.players().in_seat_order() {
                    let group = objects.filter(|slot| s.controller(slot) == seat);
                    if !group.is_empty() {
                        found(group);
                    }
                }
            } else if let Some(first) = controllers[0]
                && controllers.iter().all(|&c| c == Some(first))
            {
                let group = objects.filter(|slot| s.controller(slot) == first);
                if !group.is_empty() {
                    found(group);
                }
            }
        }
        Quality::PermanentType | Quality::CardType => {
            let shared = types_in_all(s, t, quality, chosen);
            for &(one, _) in vellum_card::Types::NAMED {
                if !shared.contains(one) {
                    continue;
                }
                let group = objects.filter(|slot| s.types(t, slot).contains(one));
                if !group.is_empty() {
                    found(group);
                }
            }
        }
        Quality::BasicLandType
        | Quality::Color
        | Quality::Power
        | Quality::Name
        | Quality::CounterKind
        | Quality::ColorPair
        | Quality::ManaValue
        | Quality::ManaCost
        | Quality::PlaneswalkerType => {
            unreachable!("the definition check refuses this quality for sharing")
        }
    }
}

/// The types that count for `quality`, permanent types or card types, that every one of
/// `targets` has, all of them for none, read of a target that has
/// left the battlefield as it last existed there (see CR 608.2b).
fn types_in_all<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    quality: Quality,
    targets: impl Iterator<Item = ObjectRef<L>>,
) -> vellum_card::Types {
    let all = if quality == Quality::PermanentType {
        vellum_card::Types::PERMANENT
    } else {
        (vellum_card::Types::NAMED.iter())
            .fold(vellum_card::Types::NONE, |all, &(one, _)| all.union(one))
    };
    targets.fold(all, |shared, target| {
        let types = if s.is_current(target) {
            s.types(t, target.slot)
        } else {
            s.last_known(target)
                .map_or(vellum_card::Types::NONE, |row| row.derived.types)
        };
        shared.intersection(types)
    })
}

/// The controller of each of `targets`, read of a target that has left the battlefield as it
/// last existed there (see CR 608.2b).
fn controllers_of<L: Layout>(
    s: &State<L>,
    targets: impl Iterator<Item = ObjectRef<L>>,
) -> Vec<Option<Seat>> {
    targets
        .map(|target| {
            if s.is_current(target) {
                Some(s.controller(target.slot))
            } else {
                s.last_known(target).map(|row| row.derived.controller)
            }
        })
        .collect()
}

/// Whether every target in `targets` shares `quality` with the rest.
fn shares_all<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    quality: Quality,
    targets: impl Iterator<Item = ObjectRef<L>>,
) -> bool {
    match quality {
        Quality::CreatureType => one_in_all(t, &types_of(s, t, targets)),
        Quality::Controller => {
            let controllers = controllers_of(s, targets);
            controllers
                .first()
                .copied()
                .flatten()
                .is_some_and(|first| controllers.iter().all(|&c| c == Some(first)))
        }
        Quality::PermanentType | Quality::CardType => {
            types_in_all(s, t, quality, targets) != vellum_card::Types::NONE
        }
        Quality::BasicLandType
        | Quality::Color
        | Quality::Power
        | Quality::Name
        | Quality::CounterKind
        | Quality::ColorPair
        | Quality::ManaValue
        | Quality::ManaCost
        | Quality::PlaneswalkerType => {
            unreachable!("the definition check refuses this quality for sharing")
        }
    }
}

/// Calls `found` with the members of `objects` that have each creature type every one of
/// `chosen` has, one type at a time.
///
/// A changeling has every creature type, numbered by the game or not (see CR 702.73a), so two
/// of them share one even in a game whose cards name none. A type that no card names, given by
/// an effect, may differ between two objects, so its group is the changelings and the one object
/// that has it.
fn each_group<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    chosen: &[GameSubtypes],
    mut found: impl FnMut(Bitboard<L::Slot>),
) {
    let mut others = chosen.iter().filter(|types| !types.every_creature_type());
    let every = || objects.filter(|slot| creature_types(s, t, slot).every_creature_type());
    match others.next() {
        None => {
            let every = every();
            found(every);
            // Each goes with every changeling, both those among `objects` and those already
            // in `chosen`, which leaves none among `objects` when the one changeling was chosen.
            let unnamed = objects.filter(|slot| {
                let types = creature_types(s, t, slot);
                types.unnamed_creature_type() && !types.every_creature_type()
            });
            for slot in unnamed.one_per_stack().sorted(|slot| slot) {
                let mut group = every;
                group.insert(slot);
                found(group);
            }
        }
        Some(first) if first.unnamed_creature_type() && others.next().is_none() => found(every()),
        Some(_) => {}
    }
    for (n, _) in t.subtypes().creature_types() {
        if chosen.iter().all(|types| types.has_creature_type(n)) {
            found(objects.filter(|slot| creature_types(s, t, slot).has_creature_type(n)));
        }
    }
}

/// The creature types of each of `targets`, read of a target that has left the
/// battlefield as it last existed there: Secret Tunnel's ruling, "If one of the two creatures
/// leaves the battlefield before Secret Tunnel's ability resolves, the other still can't be
/// blocked this turn as long as it has a creature type that the other card had as it left the
/// battlefield."
pub(super) fn types_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    targets: impl Iterator<Item = ObjectRef<L>>,
) -> Vec<GameSubtypes> {
    targets
        .map(|target| {
            if s.is_current(target) {
                creature_types(s, t, target.slot)
            } else {
                s.last_known(target)
                    .map_or(GameSubtypes::NONE, |row| row.derived.subtypes)
            }
        })
        .collect()
}

/// Whether one creature type is in every set of `types`.
pub(in crate::casting) fn one_in_all(t: &GameTable, types: &[GameSubtypes]) -> bool {
    // Changelings share a type no card names with one other object, not with two (see
    // CR 702.73a).
    let mut others = types.iter().filter(|types| !types.every_creature_type());
    others
        .next()
        .is_none_or(|first| first.unnamed_creature_type() && others.next().is_none())
        || (t.subtypes().creature_types())
            .any(|(n, _)| types.iter().all(|types| types.has_creature_type(n)))
}

/// The limit on the total of a spec's targets, for a spell or ability with `x` announced: a fixed
/// number, that X, or the number `carried` by a triggered ability, which the load check
/// takes and no other (`vellum_card`'s `Malformed::TargetsTogether`).
pub(super) fn limit(x: u64, carried: Option<u64>, amount: &Amount) -> i64 {
    let count = |n: u64| i64::try_from(n).unwrap_or(i64::MAX);
    if let Amount::Fixed(n) = *amount {
        i64::from(n)
    } else if matches!(amount, Amount::X) {
        count(x)
    } else {
        debug_assert!(matches!(amount, Amount::Carried));
        carried.map_or(0, count)
    }
}

/// [`limit`] for the spell or ability `entry`.
fn limit_of<L: Layout>(entry: &StackEntry<L>, amount: &Amount) -> i64 {
    let carried = entry.info().map(|info| info.amount.to_u64());
    limit(entry.x.to_u64(), carried, amount)
}

/// What is left of the limit once the targets chosen for `c.spec` are counted.
fn room<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    (stat, amount): (Stat, &Amount),
    chosen: impl Iterator<Item = Target<L>>,
) -> i64 {
    chosen
        .filter_map(|target| s.current(target.as_object()?))
        .fold(limit_of(entry, amount), |room, object| {
            room.saturating_sub(s.filter_stat(t, object.reference().slot, stat))
        })
}

/// The numbers of `objects`, from the smallest, one for each object of a stack of tokens up to
/// `most` in all.
fn numbers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    stat: Stat,
    most: usize,
) -> Vec<i64> {
    let mut numbers = Vec::new();
    for slot in objects.one_per_stack().sorted(|slot| slot) {
        let copies = usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX);
        numbers.extend(std::iter::repeat_n(
            s.filter_stat(t, slot, stat),
            copies.min(most),
        ));
    }
    vellum_kernel::sorting::sort(&mut numbers);
    numbers
}

/// The most targets of a spec with a total that can be chosen together from `objects`, before
/// any is (see CR 601.2c: "the player announces how many targets they will choose before they
/// announce those targets"): as many of the smallest as fit.
#[cold]
#[inline(never)]
pub(in crate::casting) fn most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    (stat, amount): (Stat, &Amount),
    objects: Bitboard<L::Slot>,
) -> u64 {
    most_within(s, t, limit_of(entry, amount), stat, objects)
}

/// How many of `objects`, from the smallest, have numbers that add up to no more than `room`.
pub(super) fn most_within<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    mut room: i64,
    stat: Stat,
    objects: Bitboard<L::Slot>,
) -> u64 {
    let mut most = 0;
    for number in numbers(s, t, objects, stat, usize::from(u8::MAX)) {
        room = room.saturating_sub(number);
        if room < 0 {
            break;
        }
        most += 1;
    }
    most
}

/// Narrows `set`, the options for the next target of `spec`, to those that can stand beside
/// the targets already chosen for it and leave enough others for the targets still to choose.
#[cold]
#[inline(never)]
pub(super) fn announce<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    set: &mut TargetSet<L>,
) {
    let CastStep::Target { left } = c.step else {
        return;
    };
    let chosen = || (entry.targets.iter().copied()).filter(|target| target.spec() == c.spec);
    if let Some(quality) = spec.sharing {
        let mut found = Bitboard::EMPTY;
        each_sharing_group(
            s,
            t,
            quality,
            set.objects,
            chosen().filter_map(Target::as_object),
            |group| {
                if s.each_token(group).count() >= left.into() {
                    found |= group;
                }
            },
        );
        set.objects = found;
    }
    if spec.no_shared_type {
        let chosen = chosen().filter_map(Target::as_object);
        set.objects = super::unshared::next(s, t, set.objects, chosen);
    }
    if let Some(stat) = spec.same_value {
        let mut found = Bitboard::EMPTY;
        let chosen = chosen().filter_map(Target::as_object);
        each_equal_group(s, t, stat, set.objects, chosen, |group| {
            if s.each_token(group).count() >= left.into() {
                found |= group;
            }
        });
        set.objects = found;
    }
    if let Some((stat, amount)) = spec.total {
        let room = room(s, t, entry, (stat, amount), chosen());
        let after = usize::from(left.saturating_sub(1));
        let numbers = numbers(s, t, set.objects, stat, after + 1);
        set.objects = set.objects.filter(|slot| {
            let own = s.filter_stat(t, slot, stat);
            // The smallest others, one of this object's own number left out.
            let mut skipped = false;
            let others = numbers.iter().filter(|&&number| {
                let own_number = !skipped && number == own;
                skipped |= own_number;
                !own_number
            });
            let least = (others.take(after)).fold(own, |sum, &number| sum.saturating_add(number));
            least <= room
        });
    }
}

/// Narrows `set`, the new targets the target at `place` of `entry` may have, to those that can
/// stand beside the other targets of its spec (see CR 115.7a, and see CR 707.10c, whose new
/// targets "must be legal"). Those at places below `decided` have had their choice.
#[cold]
#[inline(never)]
pub(super) fn change<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    (place, decided): (TargetPlace, usize),
    set: &mut TargetSet<L>,
) {
    if spec.no_shared_type {
        set.objects = super::unshared::change(s, t, entry, (place, decided), set.objects);
    }
    let own = entry.targets.as_slice()[place.index()].spec();
    let others = || {
        placed(entry.targets.as_slice())
            .filter(move |&(other, target)| other != place && target.spec() == own)
            .map(|(_, target)| target)
    };
    if let Some(stat) = spec.same_value {
        let mut found = Bitboard::EMPTY;
        let others = others().filter_map(Target::as_object);
        each_equal_group(s, t, stat, set.objects, others, |group| found |= group);
        set.objects = found;
    }
    if let Some(quality) = spec.sharing {
        match quality {
            Quality::CreatureType => {
                let types = types_of(s, t, others().filter_map(Target::as_object));
                set.objects = set.objects.filter(|slot| {
                    let mut all = types.clone();
                    all.push(creature_types(s, t, slot));
                    one_in_all(t, &all)
                });
            }
            Quality::Controller => {
                let controllers = controllers_of(s, others().filter_map(Target::as_object));
                set.objects = set.objects.filter(|slot| {
                    let controller = s.controller(slot);
                    controllers.iter().all(|&c| c == Some(controller))
                });
            }
            Quality::PermanentType | Quality::CardType => {
                let shared = types_in_all(s, t, quality, others().filter_map(Target::as_object));
                set.objects = set.objects.filter(|slot| {
                    s.types(t, slot).intersection(shared) != vellum_card::Types::NONE
                });
            }
            Quality::BasicLandType
            | Quality::Color
            | Quality::Power
            | Quality::Name
            | Quality::CounterKind
            | Quality::ColorPair
            | Quality::ManaValue
            | Quality::ManaCost
            | Quality::PlaneswalkerType => {
                unreachable!("the definition check refuses this quality for sharing")
            }
        }
    }
    if let Some((stat, amount)) = spec.total {
        let room = room(s, t, entry, (stat, amount), others());
        set.objects = (set.objects).filter(|slot| s.filter_stat(t, slot, stat) <= room);
    }
}

/// Whether the targets of `entry` for the spec `target` was chosen for are still what the spec
/// asks them to be to each other, as `entry` resolves (see [CR 608.2b]): "Other changes to the
/// game state may cause a target to no longer be legal; for example, its characteristics may
/// have changed". Two creatures that no longer share a creature type are both illegal, while
/// one whose partner has left is compared with what that was.
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[cold]
#[inline(never)]
pub(super) fn still_legal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    spec: &TargetSpec,
    target: Target<L>,
) -> bool {
    let all = || (entry.targets.iter().copied()).filter(|other| other.spec() == target.spec());
    let shares = spec
        .sharing
        .is_none_or(|quality| shares_all(s, t, quality, all().filter_map(Target::as_object)));
    let apart = !spec.no_shared_type
        || super::unshared::still_apart(s, t, all().filter_map(Target::as_object));
    // Only the targets that are otherwise legal are compared.
    let equal = spec.same_value.is_none_or(|stat| {
        let legal =
            super::entry_candidates(s, t, entry, spec, super::Itself::resolving(entry)).objects;
        let mut values = all()
            .filter_map(Target::as_object)
            .filter(|&object| s.is_current(object) && legal.contains(object.slot))
            .map(|object| s.filter_stat(t, object.slot, stat));
        let first = values.next();
        values.all(|value| Some(value) == first)
    });
    shares
        && apart
        && equal
        && spec
            .total
            .is_none_or(|total| room(s, t, entry, total, all()) >= 0)
}

/// What the targets being chosen may be together, for a prompt that takes them in one go:
/// which of those offered can stand beside the ones already picked.
#[derive(Clone, Debug)]
pub struct Together<L: Layout> {
    /// The objects offered that share a creature type or an equal number, a set for each, where
    /// the targets must: every pick must be in one set. Where the two targets must share none, a set
    /// for each pair that does.
    pub sharing: Option<Vec<Bitboard<L::Slot>>>,
    /// The limit on the total of the targets, where they have one.
    pub total: Option<Total<L>>,
}

/// A limit on the total of the targets being chosen.
#[derive(Clone, Debug)]
pub struct Total<L: Layout> {
    /// What is left of it for the targets still to choose.
    pub limit: i64,
    /// What each object offered counts for it.
    pub counts: Vec<(L::Slot, i64)>,
}

/// [`Together`] for the targets the spell or ability being announced asks for now, if they are
/// compared with each other.
pub fn targets_together<L: Layout>(s: &State<L>, t: &GameTable) -> Option<Together<L>> {
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    if !matches!(c.step, CastStep::TargetCount | CastStep::Target { .. }) {
        return None;
    }
    let entry = s.stack().last()?;
    let spec = super::target_spec(s, t, entry, c.spec).filter(|spec| compared(spec))?;
    let objects = super::target_options(s, t, c).objects;
    let chosen = || (entry.targets.iter().copied()).filter(|target| target.spec() == c.spec);
    Some(Together {
        sharing: if let Some(stat) = spec.same_value {
            let mut groups = Vec::new();
            let chosen = chosen().filter_map(Target::as_object);
            each_equal_group(s, t, stat, objects, chosen, |group| groups.push(group));
            Some(groups)
        } else if let Some(quality) = spec.sharing {
            let mut groups = Vec::new();
            each_sharing_group(
                s,
                t,
                quality,
                objects,
                chosen().filter_map(Target::as_object),
                |group| groups.push(group),
            );
            Some(groups)
        } else if spec.no_shared_type {
            let chosen = chosen().filter_map(Target::as_object);
            Some(super::unshared::groups(s, t, objects, chosen))
        } else {
            None
        },
        total: spec.total.map(|total| {
            let counts = (objects.one_per_stack().sorted(|slot| slot).into_iter())
                .map(|slot| (slot, s.filter_stat(t, slot, total.0)))
                .collect();
            Total {
                limit: room(s, t, entry, total, chosen()),
                counts,
            }
        }),
    })
}
