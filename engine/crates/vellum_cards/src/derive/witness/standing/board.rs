//! The permanents and graveyard cards that tell a filter apart from its neighbours: one that
//! the filter accepts and its neighbours refuse, and one that only a neighbour accepts.
//!
//! "Another multicolored permanent" and "another colored permanent" agree about a two-color
//! creature and about a land. Only a permanent of one color shows which of the two a card says.

use vellum_card::words::Words;
use vellum_card::{
    CardDef, Comparison, CounterKind, Filter, Keywords, Objects, Players, Seat, Stat, StatValue,
    Supertypes, Types, Zone,
};
use vellum_scenario::{P0, P1, Permanent};

use crate::derive::position::Place;
use crate::derive::position::partners;
use crate::derive::recipe::{Opening, matches, source_name};
use crate::mutation::battlefield_filters;
use crate::{CARDS, names, props};

fn leak(filter: Filter) -> &'static Filter {
    Box::leak(Box::new(filter))
}

/// The filter of a set of permanents, and whether the set leaves out the source ("another").
/// The defending player's are the opponent's, whom the source attacks.
pub(super) fn permanents(objects: Objects) -> Option<(Filter, bool)> {
    match objects {
        Objects::All {
            zone: Zone::Battlefield,
            filter,
        } if filter.reads_defending_player() => Some((of_the_opponent(filter), false)),
        Objects::All {
            zone: Zone::Battlefield,
            filter,
        } => Some((filter, false)),
        Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: Players::DefendingPlayer,
            filter,
        } => Some((both(filter, &[THEIRS]), false)),
        Objects::Other(inner) => permanents(*inner).map(|(filter, _)| (filter, true)),
        _ => None,
    }
}

const THEIRS: Filter = Filter::Whose(&Players::EachOpponent);

/// `filter` with "an opponent controls" for "defending player controls".
fn of_the_opponent(filter: Filter) -> Filter {
    if let Filter::All(parts) = filter {
        let parts = parts.iter().map(|&part| of_the_opponent(part)).collect();
        Filter::All(Vec::leak(parts))
    } else if filter == Filter::Whose(&Players::DefendingPlayer) {
        THEIRS
    } else {
        filter
    }
}

/// An object that `filter` and each of `more` accept.
fn both(filter: Filter, more: &[Filter]) -> Filter {
    Filter::All(Vec::leak([&[filter], more].concat()))
}

pub(super) fn not(filter: Filter) -> Filter {
    Filter::Not(leak(filter))
}

/// "With toughness `n` or greater", or `n` or less.
pub(super) fn toughness(cmp: Comparison, n: i8) -> Filter {
    Filter::Stat {
        stat: Stat::Toughness,
        cmp,
        value: StatValue::Number(n),
    }
}

/// `filter` without its requirement of a counter, and the counter it requires. A permanent
/// that a position starts with gets its counters from the position, not from its card.
pub(super) fn without_counter(filter: Filter) -> (Filter, Option<CounterKind>) {
    let Filter::All(parts) = filter else {
        return (filter, None);
    };
    let kind = parts.iter().find_map(|part| match part {
        Filter::WithCounter(Some(kind)) => Some(*kind),
        _ => None,
    });
    let rest = parts
        .iter()
        .copied()
        .filter(|part| !matches!(part, Filter::WithCounter(_)))
        .collect();
    (Filter::All(Vec::leak(rest)), kind)
}

/// Which permanents a position starts with to tell `filter` from its neighbours.
pub(super) struct Partners {
    /// A permanent that `filter` accepts and as many of its neighbours as possible refuse, with
    /// the player who controls it.
    pub(super) matching: (Seat, Permanent),
    /// For each neighbour that accepts `matching` too, a permanent it accepts and `filter`
    /// refuses.
    pub(super) near: Vec<(Seat, Permanent)>,
}

/// The [`Partners`] of `filter`, each of which also meets every one of `wanted`.
pub(super) fn partners(def: &CardDef, filter: Filter, wanted: &[Filter]) -> Option<Partners> {
    let find = |filter| partners::candidate(def, filter, &|_| false);
    let mut chosen = both(filter, wanted);
    let mut matching = find(chosen)?;
    let mut accepted = Vec::new();
    for neighbour in battlefield_filters(filter) {
        let narrower = both(chosen, &[not(neighbour)]);
        if let Some(found) = find(narrower) {
            (chosen, matching) = (narrower, found);
        } else {
            accepted.push(neighbour);
        }
    }
    let near = accepted
        .into_iter()
        .filter_map(|neighbour| find(both(neighbour, &[&[not(filter)], wanted].concat())))
        .collect();
    Some(Partners { matching, near })
}

/// Requirements on a partner that comes in several copies: the legend rule would leave one.
pub(super) fn several(count: usize) -> &'static [Filter] {
    const NONLEGENDARY: &[Filter] = &[Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY))];
    if count > 1 { NONLEGENDARY } else { &[] }
}

/// A creature without `keywords`, so that an ability that gives them changes it.
pub(super) fn lacking(keywords: Keywords) -> Filter {
    not(Filter::Keywords(keywords))
}

/// A card that `filter` accepts in a graveyard and that each neighbour of the filter refuses
/// where some card is like that, among plain cards first.
pub(super) fn graveyard_card(def: &CardDef, filter: Filter) -> Option<&'static str> {
    let neighbours = battlefield_filters(filter);
    let accepts = |name: &str, filter| {
        CARDS
            .get(name)
            .is_some_and(|card| matches(filter, card, P0, Zone::Graveyard))
    };
    let pool = || {
        [names::ISLAND, props::VANILLA.card, props::ARTIFACT.card]
            .into_iter()
            .chain(crate::derive::partner_cards().iter().map(|card| card.name))
            .filter(|&name| name != def.name && accepts(name, filter))
    };
    pool()
        .find(|name| neighbours.iter().all(|&n| !accepts(name, n)))
        .or_else(|| pool().next())
}

/// Put `permanent` on `player`'s battlefield as `opening` begins.
pub(super) fn add(opening: &mut Opening, def: &CardDef, player: Seat, permanent: Permanent) {
    let setup = &mut opening.start.setup.players[player.index()];
    setup.permanents = Vec::leak([setup.permanents, &[permanent]].concat());
    if !permanent.token {
        opening.admit(def, permanent.card);
    }
}

/// Keep the permanents of `player` that `kept` accepts.
pub(super) fn retain(opening: &mut Opening, player: Seat, kept: impl Fn(&Permanent) -> bool) {
    let setup = &mut opening.start.setup.players[player.index()];
    let mut permanents = setup.permanents.to_vec();
    permanents.retain(kept);
    setup.permanents = Vec::leak(permanents);
}

/// Take away the opponent's permanents that `filter` accepts.
pub(super) fn clear_opponent(opening: &mut Opening, filter: Filter) {
    retain(opening, P1, |p| {
        !(CARDS.get(p.card)).is_some_and(|card| matches(filter, card, P1, Zone::Battlefield))
    });
}

/// Start each permanent of `player`'s as `changed` returns it.
pub(super) fn change(
    opening: &mut Opening,
    player: Seat,
    changed: impl Fn(Permanent) -> Permanent,
) {
    let setup = &mut opening.start.setup.players[player.index()];
    setup.permanents = Vec::leak(setup.permanents.iter().copied().map(changed).collect());
}

pub(super) fn is_creature(permanent: &Permanent) -> bool {
    CARDS
        .get(permanent.card)
        .is_some_and(|card| card.face(permanent.face).types.contains(Types::CREATURE))
}

/// Put exactly `count` counters of `kind` on the source, and no other counters.
pub(super) fn count_on_source(
    opening: &mut Opening,
    def: &CardDef,
    place: Place,
    kind: CounterKind,
    count: u8,
) {
    let names = [def.name, source_name(def, place)];
    change(opening, P0, |mut p| {
        if names.contains(&p.card) {
            p.counters = None;
            if count > 0 {
                p = p.counters(kind, count);
            }
        }
        p
    });
}

/// Leave the players together with exactly `count` permanents that `filter` accepts, the source
/// aside when `other`: player 0's extra ones leave, and copies of `partner` are added. False
/// when no such position exists, as when the source alone is one too many.
pub(super) fn set_count(
    opening: &mut Opening,
    def: &CardDef,
    (filter, other): (Filter, bool),
    partner: Option<(Seat, Permanent)>,
    count: usize,
) -> bool {
    let counted = |player, p: &Permanent| {
        !(other && p.card == def.name)
            && CARDS
                .get(p.card)
                .is_some_and(|card| matches(filter, card, player, Zone::Battlefield))
    };
    let total = |opening: &Opening| -> usize {
        [P0, P1]
            .into_iter()
            .map(|player| {
                let permanents = opening.start.setup.players[player.index()].permanents;
                permanents.iter().filter(|p| counted(player, p)).count()
            })
            .sum()
    };
    let extra = total(opening).saturating_sub(count);
    let setup = &mut opening.start.setup.players[P0.index()];
    let mut permanents = setup.permanents.to_vec();
    for _ in 0..extra {
        // The last ones first: the source and the first lands of each type stay.
        let Some(at) = permanents
            .iter()
            .rposition(|p| p.card != def.name && counted(P0, p))
        else {
            return false;
        };
        permanents.remove(at);
    }
    setup.permanents = Vec::leak(permanents);
    for _ in total(opening)..count {
        let Some((player, permanent)) = partner else {
            return false;
        };
        add(opening, def, player, permanent);
    }
    total(opening) == count
}

/// Whether a creature face of `def` has this subtype printed on it.
pub(super) fn has_subtype(face: &vellum_card::Face, subtype: vellum_card::Subtype) -> bool {
    face.subtypes.read(&Words::NONE).contains(subtype)
}
