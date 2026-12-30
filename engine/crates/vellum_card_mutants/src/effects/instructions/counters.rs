//! Neighbours of instructions that give a player counters or offer a payment of counters or
//! mana.

use vellum_card::{
    Amount, Cost, CostPart, CounterKind, DividedTotal, Effect, Filter, ManaCost, Objects, Players,
    SpecIx, Zone,
};

use super::super::super::costs::{parts, unsigned};
use super::super::super::operands::{
    amounts, chooser, counters as object_counters, objects_in, objects_of, player_count,
    player_counters as counter_kinds,
};
use super::super::super::targets::{Scope, filters_in};
use super::super::super::{Kind, leak_slice};

/// Divided counter distribution (`Amount::Divided`): substituting `objects` while keeping
/// `Amount::Divided` fails `CardDef::check`, so test another object with the full count, plus
/// putting the full count or one more on each target, and another counter kind.
pub(super) fn divided_counters(
    which: Objects,
    kind: CounterKind,
    spec: SpecIx,
    total: DividedTotal,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let (full, more) = match total {
        DividedTotal::Fixed(n) => (Amount::Fixed(n), Amount::Fixed(n + 1)),
        DividedTotal::X => (Amount::X, Amount::Plus(1, &Amount::X)),
        DividedTotal::Carried => (Amount::Carried, Amount::Plus(1, &Amount::Carried)),
        DividedTotal::Of(amount) | DividedTotal::UpTo(amount) => (*amount, Amount::Plus(1, amount)),
    };
    objects_of(
        which,
        |objects| Effect::AddCounters {
            objects,
            kind,
            count: full,
        },
        add,
    );
    let all_each = Effect::AddCounters {
        objects: which,
        kind,
        count: full,
    };
    add(
        Kind::EffectObjects,
        "all counters to each target".to_owned(),
        all_each,
    );
    let more_each = Effect::AddCounters {
        objects: which,
        kind,
        count: more,
    };
    let count = usize::from(super::super::accepted(more_each));
    super::super::super::noted("Amount", &Amount::Divided { spec, total }, count);
    add(Kind::Amount, format!("{more:?} to each target"), more_each);
    for (name, kind) in object_counters(kind) {
        add(
            Kind::PlacedCounter,
            name,
            Effect::AddCounters {
                objects: which,
                kind,
                count: Amount::Divided { spec, total },
            },
        );
    }
}

/// Counters distributed among untargeted permanents ([`Effect::DistributeCounters`]): other
/// permanents, another number, another kind, and the full count on each.
pub(super) fn distributed(
    which: Objects,
    kind: CounterKind,
    count: u8,
    some: bool,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |objects, kind, count| Effect::DistributeCounters {
        objects,
        kind,
        count,
        some,
    };
    objects_of(which, |objects| build(objects, kind, count), add);
    for count in [count + 1, count - 1] {
        let name = format!("distribute {count}");
        add(Kind::Amount, name, build(which, kind, count));
    }
    for (name, kind) in object_counters(kind) {
        add(Kind::PlacedCounter, name, build(which, kind, count));
    }
    add(
        Kind::EffectObjects,
        "all counters on each".to_owned(),
        Effect::AddCounters {
            objects: which,
            kind,
            count: Amount::Fixed(count),
        },
    );
}

/// [`Effect::DistributeCountersBy`]: other permanents, another kind, and one counter in place of
/// the number counted.
pub(super) fn distributed_by(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::DistributeCountersBy {
        objects: which,
        kind,
        count,
        some,
    } = effect
    else {
        return;
    };
    let build = |objects, kind| Effect::DistributeCountersBy {
        objects,
        kind,
        count,
        some,
    };
    objects_of(which, |objects| build(objects, kind), add);
    for (name, kind) in object_counters(kind) {
        add(Kind::PlacedCounter, name, build(which, kind));
    }
    add(
        Kind::Amount,
        "distribute 1".to_owned(),
        Effect::DistributeCounters {
            objects: which,
            kind,
            count: 1,
            some,
        },
    );
}

pub(super) fn player_counters(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        Effect::AddPlayerCounters {
            player,
            kind,
            count,
        } => {
            player_count(
                player,
                count,
                |player, count| Effect::AddPlayerCounters {
                    player,
                    kind,
                    count,
                },
                add,
            );
            for (name, kind) in counter_kinds(kind) {
                add(
                    Kind::PlacedCounter,
                    name,
                    Effect::AddPlayerCounters {
                        player,
                        kind,
                        count,
                    },
                );
            }
        }
        Effect::RemovePlayerCounters {
            player,
            kind,
            count,
            up_to,
        } => {
            player_count(
                player,
                count,
                |player, count| Effect::RemovePlayerCounters {
                    player,
                    kind,
                    count,
                    up_to,
                },
                add,
            );
        }
        Effect::MayPayAnyCounters { player, kind } => {
            for (name, player) in chooser(player) {
                add(
                    Kind::EffectPlayers,
                    name,
                    Effect::MayPayAnyCounters { player, kind },
                );
            }
        }
        Effect::MayPay { player, cost } => {
            for (name, player) in chooser(player) {
                add(Kind::EffectPlayers, name, Effect::MayPay { player, cost });
            }
            if let Some((filter, mana)) = cost.discard_or_mana() {
                return either_way(player, filter, mana, add);
            }
            if let Some(ways) = cost.mana_choice() {
                return fewer_ways(player, ways, add);
            }
            if cost.parts().is_empty() {
                for generic in unsigned(cost.mana.generic) {
                    let mana = ManaCost {
                        generic,
                        ..cost.mana
                    };
                    add(
                        Kind::Amount,
                        format!("generic {generic}"),
                        Effect::MayPay {
                            player,
                            cost: Cost::mana(mana),
                        },
                    );
                }
            }
            // Life and counters: one more or one fewer of each part, or the part dropped.
            for (name, parts) in parts(cost.parts()) {
                add(
                    Kind::Amount,
                    name,
                    Effect::MayPay {
                        player,
                        cost: Cost::of(cost.mana, parts),
                    },
                );
            }
        }
        _ => unreachable!("only instructions about counters on players or optional payments"),
    }
}

/// "You may pay {G}, {W}, or {U}": without each of the ways to pay.
fn fewer_ways(player: Players, ways: &'static [Cost], add: &mut impl FnMut(Kind, String, Effect)) {
    for dropped in 0..ways.len() {
        let mut left = ways.to_vec();
        left.remove(dropped);
        let cost = match *left {
            [only] => only,
            _ => Cost::of_parts(leak_slice(vec![CostPart::OneOf(leak_slice(left))])),
        };
        let effect = Effect::MayPay { player, cost };
        add(Kind::Amount, format!("way {dropped} dropped"), effect);
    }
}

/// "You may discard a card or pay {2}": the mana alone, one more or one fewer generic mana
/// beside the discard, and another kind of card to discard.
fn either_way(
    player: Players,
    filter: Filter,
    mana: ManaCost,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let paying = |cost: Cost| Effect::MayPay { player, cost };
    let either = |filter: Filter, mana: ManaCost| {
        let discard = Cost::of_parts(leak_slice(vec![CostPart::discard(filter)]));
        let ways = leak_slice(vec![discard, Cost::mana(mana)]);
        paying(Cost::of_parts(leak_slice(vec![CostPart::OneOf(ways)])))
    };
    let name = "the mana alone".to_owned();
    add(Kind::Amount, name, paying(Cost::mana(mana)));
    for generic in unsigned(mana.generic) {
        let changed = ManaCost { generic, ..mana };
        if !changed.is_empty() {
            let name = format!("generic {generic}");
            add(Kind::Amount, name, either(filter, changed));
        }
    }
    for (name, filter) in filters_in(filter, Scope::for_zone(Zone::Hand)) {
        add(
            Kind::Amount,
            format!("discard {name}"),
            either(filter, mana),
        );
    }
}

/// "Double the number of each kind of counter": against +1/+1 counters alone. A doubling of one
/// kind has no such neighbour.
pub(super) fn one_kind_doubled(
    objects: Objects,
    kind: Option<CounterKind>,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    if kind.is_none() {
        let kind = Some(CounterKind::PlusOne);
        let name = "+1/+1 counters alone".to_owned();
        add(
            Kind::PlacedCounter,
            name,
            Effect::DoubleCounters { objects, kind },
        );
    }
}

pub(super) fn double(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        Effect::DoubleCounters { objects, kind } => {
            one_kind_doubled(objects, kind, add);
            objects_of(
                objects,
                |objects| Effect::DoubleCounters { objects, kind },
                add,
            );
        }
        Effect::DoublePlayerCounters { player, kind } => {
            for (name, player) in chooser(player) {
                add(
                    Kind::EffectPlayers,
                    name,
                    Effect::DoublePlayerCounters { player, kind },
                );
            }
        }
        _ => unreachable!("only double-counter effects"),
    }
}

/// "Put its counters on" (`Effect::PutCountersOf`): the counters of another object, or put on
/// another object.
pub(super) fn counters_of(from: Objects, to: Objects, add: &mut impl FnMut(Kind, String, Effect)) {
    for (name, from) in objects_in(from, &|from| Effect::PutCountersOf { from, to }) {
        let effect = Effect::PutCountersOf { from, to };
        add(Kind::EffectObjects, format!("counters of {name}"), effect);
    }
    for (name, to) in objects_in(to, &|to| Effect::PutCountersOf { from, to }) {
        let effect = Effect::PutCountersOf { from, to };
        add(Kind::EffectObjects, format!("counters on {name}"), effect);
    }
}

/// "Put a +1/+1 counter and a trample counter on [objects]" on other objects, or with only the
/// first kind.
pub(super) fn kinds(
    objects: Objects,
    kinds: &'static [(CounterKind, u8)],
    add: &mut impl FnMut(Kind, String, Effect),
) {
    objects_of(
        objects,
        |objects| Effect::AddCounterKinds { objects, kinds },
        add,
    );
    if let Some(&(kind, count)) = kinds.first() {
        let count = Amount::Fixed(count);
        let first = Effect::AddCounters {
            objects,
            kind,
            count,
        };
        add(Kind::PlacedCounter, "only the first kind".to_owned(), first);
    }
}

/// "Put a +1/+1 counter on it and a +1/+1 counter on this creature" with either object another
/// or left out, another number, or another kind.
pub(super) fn to_both(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::AddCountersToBoth {
        first,
        second,
        kind,
        count,
    } = effect
    else {
        return;
    };
    let build = |first, second, kind, count| Effect::AddCountersToBoth {
        first,
        second,
        kind,
        count,
    };
    for (name, other) in objects_in(first, &|first| build(first, second, kind, count)) {
        let effect = build(other, second, kind, count);
        add(Kind::EffectObjects, format!("first: {name}"), effect);
    }
    for (name, other) in objects_in(second, &|second| build(first, second, kind, count)) {
        let effect = build(first, other, kind, count);
        add(Kind::EffectObjects, format!("second: {name}"), effect);
    }
    for (name, objects) in [("first", first), ("second", second)] {
        let only = Effect::AddCounters {
            objects,
            kind,
            count: Amount::Fixed(count),
        };
        add(Kind::EffectObjects, format!("only the {name}"), only);
    }
    let more = build(first, second, kind, count + 1);
    add(Kind::Amount, format!("{} each", count + 1), more);
    for (name, kind) in object_counters(kind) {
        add(Kind::PlacedCounter, name, build(first, second, kind, count));
    }
}

/// "Put up to three lore counters on it" with another limit, and "enters with an additional
/// +1/+1 counter on it for each Wolf you control" with another number, each on other objects
/// or of another kind.
pub(super) fn up_to_and_entering(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        Effect::AddCountersUpTo {
            objects,
            kind,
            most,
        } => {
            let build = |objects, kind, most| Effect::AddCountersUpTo {
                objects,
                kind,
                most,
            };
            objects_of(objects, |objects| build(objects, kind, most), add);
            add(
                Kind::Amount,
                format!("up to {}", most + 1),
                build(objects, kind, most + 1),
            );
            if most > 1 {
                add(
                    Kind::Amount,
                    format!("up to {}", most - 1),
                    build(objects, kind, most - 1),
                );
            }
            add(
                Kind::Amount,
                format!("exactly {most}"),
                Effect::AddCounters {
                    objects,
                    kind,
                    count: Amount::Fixed(most),
                },
            );
            for (name, kind) in object_counters(kind) {
                add(Kind::PlacedCounter, name, build(objects, kind, most));
            }
        }
        Effect::EntersWithAdditional {
            spells,
            kind,
            count,
        } => {
            let build = |spells, kind, count| Effect::EntersWithAdditional {
                spells,
                kind,
                count,
            };
            objects_of(spells, |spells| build(spells, kind, count), add);
            for (name, count) in amounts(count) {
                add(Kind::Amount, name, build(spells, kind, count));
            }
            for (name, kind) in object_counters(kind) {
                add(Kind::PlacedCounter, name, build(spells, kind, count));
            }
        }
        _ => {}
    }
}

/// Several counters moved ([`Effect::MoveOneOfEachMissingCounter`], [`Effect::MoveSomeCounters`],
/// which `build` makes): the other of the two ways to choose them, the other way round, and from
/// or onto other objects.
pub(super) fn moved(
    from: Objects,
    to: Objects,
    build: &dyn Fn(Objects, Objects) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let (name, other) = if matches!(build(from, to), Effect::MoveSomeCounters { .. }) {
        (
            "one of each kind it lacks",
            Effect::MoveOneOfEachMissingCounter { from, to },
        )
    } else {
        ("one or more", Effect::MoveSomeCounters { from, to })
    };
    add(Kind::PlacedCounter, name.to_owned(), other);
    add(
        Kind::EffectObjects,
        "from and to swapped".to_owned(),
        build(to, from),
    );
    for (name, other) in objects_in(from, &|from| build(from, to)) {
        add(
            Kind::EffectObjects,
            format!("from {name}"),
            build(other, to),
        );
    }
    for (name, other) in objects_in(to, &|to| build(from, to)) {
        add(
            Kind::EffectObjects,
            format!("to {name}"),
            build(from, other),
        );
    }
}

/// The neighbours of an instruction that puts, removes or moves counters.
#[expect(clippy::too_many_lines, reason = "one arm per counter instruction")]
pub(super) fn instruction(effect: &'static Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match *effect {
        Effect::AddPlayerCounters { .. }
        | Effect::RemovePlayerCounters { .. }
        | Effect::MayPayAnyCounters { .. }
        | Effect::MayPay { .. } => {
            player_counters(*effect, add);
        }
        Effect::AddCounterOfChoice {
            objects: which,
            kinds,
        }
        | Effect::AddRandomMissingCounter {
            objects: which,
            kinds,
        } => {
            let build = |objects, kinds| {
                if matches!(effect, Effect::AddRandomMissingCounter { .. }) {
                    Effect::AddRandomMissingCounter { objects, kinds }
                } else {
                    Effect::AddCounterOfChoice { objects, kinds }
                }
            };
            objects_of(which, |which| build(which, kinds), add);
            // Each offered kind in turn is another one.
            for (at, &kind) in kinds.iter().enumerate() {
                for (name, other) in object_counters(kind) {
                    let mut offered = kinds.to_vec();
                    offered[at] = other;
                    add(Kind::PlacedCounter, name, build(which, offered.leak()));
                }
            }
        }
        Effect::AddCounters {
            objects: which,
            kind,
            count: vellum_card::Amount::Divided { spec, total },
        } => divided_counters(which, kind, spec, total, add),
        Effect::AddCounters {
            objects: which,
            kind,
            count,
        } => {
            let build = |objects, kind, count| Effect::AddCounters {
                objects,
                kind,
                count,
            };
            objects_of(which, |which| build(which, kind, count), add);
            for (name, count) in amounts(count) {
                add(Kind::Amount, name, build(which, kind, count));
            }
            for (name, kind) in object_counters(kind) {
                add(Kind::PlacedCounter, name, build(which, kind, count));
            }
        }
        Effect::RemoveCounters {
            objects: which,
            kind,
            count,
            up_to,
        } => {
            let remove = |objects| Effect::RemoveCounters {
                objects,
                kind,
                count,
                up_to,
            };
            objects_of(which, remove, add);
            for (name, count) in amounts(count) {
                add(
                    Kind::Amount,
                    name,
                    Effect::RemoveCounters {
                        objects: which,
                        kind,
                        count,
                        up_to,
                    },
                );
            }
        }
        Effect::AddCountersToBoth { .. } => to_both(*effect, add),
        Effect::PutCountersOf { from, to } => counters_of(from, to, add),
        Effect::MoveOneOfEachMissingCounter { from, to } => {
            moved(
                from,
                to,
                &|from, to| Effect::MoveOneOfEachMissingCounter { from, to },
                add,
            );
        }
        Effect::MoveSomeCounters { from, to } => {
            moved(
                from,
                to,
                &|from, to| Effect::MoveSomeCounters { from, to },
                add,
            );
        }
        Effect::PutOneOfEachTriggeredCounterKind(o) => {
            objects_of(o, Effect::PutOneOfEachTriggeredCounterKind, add);
        }
        Effect::PutTriggeredCounters(o) => {
            objects_of(o, Effect::PutTriggeredCounters, add);
        }
        Effect::AddCounterKinds {
            objects,
            kinds: offered,
        } => kinds(objects, offered, add),
        Effect::AddCountersUpTo { .. } | Effect::EntersWithAdditional { .. } => {
            up_to_and_entering(*effect, add);
        }
        // The counter moves the other way, or from or onto other objects.
        Effect::MoveCounter { kind, from, to } => {
            add(
                Kind::EffectObjects,
                "from and to swapped".to_owned(),
                Effect::MoveCounter {
                    kind,
                    from: to,
                    to: from,
                },
            );
            for (name, from) in objects_in(from, &|from| Effect::MoveCounter { kind, from, to }) {
                add(
                    Kind::EffectObjects,
                    format!("from {name}"),
                    Effect::MoveCounter { kind, from, to },
                );
            }
            for (name, to) in objects_in(to, &|to| Effect::MoveCounter { kind, from, to }) {
                add(
                    Kind::EffectObjects,
                    format!("to {name}"),
                    Effect::MoveCounter { kind, from, to },
                );
            }
            for (name, kind) in kind.into_iter().flat_map(object_counters) {
                let kind = Some(kind);
                add(
                    Kind::PlacedCounter,
                    name,
                    Effect::MoveCounter { kind, from, to },
                );
            }
        }
        _ => unreachable!("an instruction about counters"),
    }
}
