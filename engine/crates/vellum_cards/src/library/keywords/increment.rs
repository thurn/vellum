//! Increment ([CR 702.191a](https://yawgatog.com/resources/magic-rules/#R702191a)): whenever you
//! cast a spell, if the permanent is a creature and the mana spent is greater than its power or
//! toughness, put a +1/+1 counter on it.

use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

/// The card these scenarios play: a 3/4 with reach and increment.
pub const GRAFFALON: &str = names::HUNGRY_GRAFFALON;

/// Casting a spell whose mana spent equals neither stat does not trigger increment. Spending more
/// mana than power triggers it, and the paid mana is kept even if that spell is countered before
/// the trigger resolves.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("increment ignores 3 mana on a 3/4 and survives Counterspell at 4 mana")
        .interaction(&[names::CENTAUR_COURSER, names::HILL_GIANT])
        .battlefield(
            P0,
            &[
                GRAFFALON,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P0, &[names::CENTAUR_COURSER, names::HILL_GIANT])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(names::CENTAUR_COURSER),
            stack(1),
            Resolve,
            ME.counters(GRAFFALON, CounterKind::PlusOne, 0),
            ME.casts(names::HILL_GIANT),
            stack(2),
            THEM.casts(names::COUNTERSPELL),
            Resolve,
            ME.counters(GRAFFALON, CounterKind::PlusOne, 1),
            ME.pt(GRAFFALON, 4, 5),
        ]),
    Scenario::new("increment rechecks stats when grown in response")
        .interaction(&[names::HILL_GIANT, names::GIANT_GROWTH])
        .battlefield(
            P0,
            &[
                GRAFFALON,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
            ],
        )
        .hand(P0, &[names::HILL_GIANT, names::GIANT_GROWTH])
        .actions(&[
            ME.casts(names::HILL_GIANT),
            stack(2),
            ME.casts(names::GIANT_GROWTH),
            Resolve,
            ME.pt(GRAFFALON, 6, 7),
            Resolve,
            ME.counters(GRAFFALON, CounterKind::PlusOne, 0),
            Resolve,
        ]),
    // A player passes over their own trigger, so a spec moment casts their own response only
    // after the counter lands. An opposing response shows them the second check failing.
    Scenario::new("increment adds no counter after an opponent's Giant Growth in response")
        .interaction(&[names::HILL_GIANT, names::GIANT_GROWTH])
        .battlefield(
            P0,
            &[
                GRAFFALON,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .battlefield(P1, &[names::FOREST])
        .hand(P0, &[names::HILL_GIANT])
        .hand(P1, &[names::GIANT_GROWTH])
        .actions(&[
            ME.casts(names::HILL_GIANT),
            stack(2),
            THEM.casts(names::GIANT_GROWTH),
            Resolve,
            ME.pt(GRAFFALON, 6, 7),
            ME.counters(GRAFFALON, CounterKind::PlusOne, 0),
            Resolve,
        ]),
    Scenario::new("increment puts no counter on the new object Cloudshift returns")
        .interaction(&[names::HILL_GIANT, names::CLOUDSHIFT])
        .battlefield(
            P0,
            &[
                GRAFFALON,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::HILL_GIANT, names::CLOUDSHIFT])
        .actions(&[
            ME.casts(names::HILL_GIANT),
            stack(2),
            ME.casts(names::CLOUDSHIFT),
            Resolve,
            Resolve,
            ME.counters(GRAFFALON, CounterKind::PlusOne, 0),
            Resolve,
        ]),
    Scenario::new("increment on a 2/4 ignores 2 mana and triggers at 3 mana")
        .interaction(&[names::GHOSTS_OF_THE_DAMNED, names::CENTAUR_COURSER])
        .battlefield(
            P0,
            &[
                GRAFFALON,
                names::GHOSTS_OF_THE_DAMNED,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[names::GRIZZLY_BEARS, names::CENTAUR_COURSER])
        .actions(&[
            ME.activates(names::GHOSTS_OF_THE_DAMNED, 0),
            ME.targets(GRAFFALON),
            Resolve,
            ME.pt(GRAFFALON, 2, 4),
            ME.casts(names::GRIZZLY_BEARS),
            stack(1),
            Resolve,
            ME.counters(GRAFFALON, CounterKind::PlusOne, 0),
            ME.casts(names::CENTAUR_COURSER),
            stack(2),
            Resolve,
            ME.counters(GRAFFALON, CounterKind::PlusOne, 1),
            ME.pt(GRAFFALON, 3, 5),
            Resolve,
        ]),
    Scenario::new("increment on a 1/3 becoming 3/1 with 2 mana spent still adds a counter")
        .interaction(&[names::WEAKNESS, names::FLOWSTONE_EMBRACE])
        .battlefield(
            P0,
            &[
                GRAFFALON,
                names::SWAMP,
                names::MOUNTAIN,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(
            P0,
            &[
                names::WEAKNESS,
                names::FLOWSTONE_EMBRACE,
                names::GRIZZLY_BEARS,
            ],
        )
        .actions(&[
            ME.casts(names::FLOWSTONE_EMBRACE),
            Resolve,
            ME.casts(names::WEAKNESS),
            Resolve,
            ME.pt(GRAFFALON, 1, 3),
            ME.casts(names::GRIZZLY_BEARS),
            stack(2),
            ME.activates(names::FLOWSTONE_EMBRACE, 1),
            Resolve,
            ME.pt(GRAFFALON, 3, 1),
            Resolve,
            ME.counters(GRAFFALON, CounterKind::PlusOne, 1),
            ME.pt(GRAFFALON, 4, 2),
            Resolve,
        ]),
    Scenario::new("increment does not trigger while the permanent is not a creature")
        .interaction(&[names::ONE_WITH_THE_STARS, names::HILL_GIANT])
        .battlefield(
            P0,
            &[
                GRAFFALON,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::ONE_WITH_THE_STARS, names::HILL_GIANT])
        .actions(&[
            // Casting One with the Stars (4 mana > power 3) still triggers increment while
            // Graffalon is a creature; once it resolves, Graffalon stops being a creature.
            ME.casts(names::ONE_WITH_THE_STARS),
            stack(2),
            Resolve,
            ME.counters(GRAFFALON, CounterKind::PlusOne, 1),
            Resolve,
            ME.casts(names::HILL_GIANT),
            stack(1),
            Resolve,
            ME.counters(GRAFFALON, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("two Hungry Graffalons trigger increment separately")
        .interaction(&[names::HILL_GIANT])
        .battlefield(
            P0,
            &[
                GRAFFALON,
                GRAFFALON,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[names::HILL_GIANT])
        .actions(&[
            ME.casts(names::HILL_GIANT),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.counters(GRAFFALON, CounterKind::PlusOne, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GRAFFALON, SCENARIOS)];
