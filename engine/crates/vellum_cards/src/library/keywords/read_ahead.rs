//! Read ahead ([CR 702.155](https://yawgatog.com/resources/magic-rules/#R702155)).

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

/// A Saga whose chapters each leave something to see: cards drawn, a Bird, and +1/+1 counters.
const SONG: &str = names::LOVE_SONG_OF_NIGHT_AND_DAY;
const BIRD: &str = "Bird Token";
const COPY_ENCHANTMENT: &str = names::COPY_ENCHANTMENT;
const DOUBLING_SEASON: &str = names::DOUBLING_SEASON;

const fn song(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .hand(P0, &[SONG])
        .library(P0, &[names::PLAINS; 4])
        .library(P1, &[names::ISLAND; 4])
}

/// The Saga enters with the chosen number of lore counters
/// ([CR 702.155b](https://yawgatog.com/resources/magic-rules/#R702155b)): "As this Saga enters,
/// choose a number between one and this Saga's final chapter number". On the turn it enters only
/// the chapter with exactly that number triggers
/// ([CR 702.155a](https://yawgatog.com/resources/magic-rules/#R702155a)), and the later chapters
/// trigger on later turns as any Saga's do.
pub const SCENARIOS: &[Scenario] = &[
    song("A Saga that starts on chapter II skips chapter I and goes on to chapter III").actions(&[
        ME.casts(SONG),
        Resolve,
        ME.starts_on_chapter(2),
        ME.counters(SONG, CounterKind::Lore, 2),
        stack(1),
        Resolve,
        ME.controls(BIRD, 1),
        ME.has_cards(Zone::Hand, 0),
        THEM.has_cards(Zone::Hand, 0),
        advance_to(3, TurnStep::Draw),
        ME.passes(),
        ME.target_count(1),
        ME.counters(SONG, CounterKind::Lore, 3),
        Resolve,
        ME.counters(BIRD, CounterKind::PlusOne, 1),
        ME.has(Zone::Graveyard, SONG, 1),
    ]),
    // The replacement of counters applies to the chosen number, and the lore the Saga has after
    // it says which chapter triggers: chapter I does not.
    song("Doubling Season doubles the lore counters the Saga starts with")
        .interaction(&[DOUBLING_SEASON])
        .battlefield(
            P0,
            &[DOUBLING_SEASON, names::PLAINS, names::PLAINS, names::PLAINS],
        )
        .actions(&[
            ME.casts(SONG),
            Resolve,
            ME.starts_on_chapter(1),
            ME.counters(SONG, CounterKind::Lore, 2),
            Resolve,
            ME.controls(BIRD, 2),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 0),
        ]),
    // A copy has read ahead, so its controller chooses for it, reading the chapters of the Saga
    // it copies.
    Scenario::new("A copy of an opponent's Saga starts on a chapter of its own")
        .interaction(&[COPY_ENCHANTMENT])
        .battlefield(P0, &[names::ISLAND; 3])
        .battlefield(P1, &[SONG])
        .hand(P0, &[COPY_ENCHANTMENT])
        .library(P0, &[names::PLAINS; 4])
        .library(P1, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(COPY_ENCHANTMENT),
            Resolve,
            ME.picks_up_to(SONG),
            ME.starts_on_chapter(2),
            ME.counters(SONG, CounterKind::Lore, 2),
            stack(1),
            Resolve,
            ME.controls(BIRD, 1),
            ME.has_cards(Zone::Hand, 0),
            THEM.has_cards(Zone::Hand, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(SONG, SCENARIOS)];
