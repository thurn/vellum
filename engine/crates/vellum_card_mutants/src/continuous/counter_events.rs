//! Neighbours of the event a replacement of counters replaces.

use vellum_card::{CounterKind, Filter, Players, Replaced, Replacement};

use super::super::{Kind, leak};
use super::filters;

/// The replacement with another filter of permanents, kind of counter, limit to effects, player
/// who puts the counters, or players whose counters it replaces.
pub(super) fn counter_replacement_events(
    replacement: &Replacement,
    objects: &'static Filter,
    kind: Option<CounterKind>,
    only_effects: bool,
    [by, players]: [Option<Players>; 2],
    out: &mut Vec<(&'static str, Kind, String, Replacement)>,
) {
    let mut push = |name: String, replaces: Replaced| {
        out.push((
            "replacement event",
            Kind::ReplacementEvent,
            name,
            Replacement {
                replaces,
                ..*replacement
            },
        ));
    };
    for (name, changed) in filters(*objects) {
        let replaces = Replaced::Counters {
            objects: leak(changed),
            kind,
            only_effects,
            by,
            players,
        };
        push(name, replaces);
    }
    let other_kind = match kind {
        Some(_) => None,
        None => Some(CounterKind::PlusOne),
    };
    // A card that names who puts the counters, or players whose counters it replaces, has a
    // neighbour that names none. Nothing is added to a card that names neither.
    let others = [
        Some((other_kind, only_effects, by, players)),
        Some((kind, !only_effects, by, players)),
        by.map(|_| (kind, only_effects, None, players)),
        players.map(|_| (kind, only_effects, by, None)),
    ];
    for (kind, only_effects, by, players) in others.into_iter().flatten() {
        let replaces = Replaced::Counters {
            objects,
            kind,
            only_effects,
            by,
            players,
        };
        push(format!("{replaces:?}"), replaces);
    }
}
