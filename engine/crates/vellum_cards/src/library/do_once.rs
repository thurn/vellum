//! "Do this only once each turn" (`Ability::do_only_once_each_turn`), said after a triggered
//! ability's optional action ([CR 603.2h]): "A triggered ability may have an instruction
//! followed by "Do this only once each turn." This ability triggers only if its source's
//! controller has not yet taken the indicated action that turn." Taking the action is what
//! counts: declining it leaves the ability free to trigger again that turn.
//!
//! [CR 603.2h]: https://yawgatog.com/resources/magic-rules/#R6032h

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, Scenario};

use vellum_scenario_types::{ME, Resolve, advance_to, stack};

use crate::names;

pub const GREMLIN: &str = names::IRREVERENT_GREMLIN;

const BEARS: &str = names::GRIZZLY_BEARS;

/// Irreverent Gremlin's loot is taken once each turn: once its controller discards, the next
/// creature that enters that turn doesn't trigger it; a "no" leaves it free to trigger again,
/// and the next turn it triggers again.
pub const LOOT: &[Scenario] = &[
    Scenario::new("Irreverent Gremlin loots for the first Grizzly Bears and not the second")
        .battlefield(
            P0,
            &[
                GREMLIN,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[BEARS, BEARS, names::SWAMP])
        .library(P0, &[names::MOUNTAIN, names::ISLAND, names::PLAINS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks(names::SWAMP),
            ME.has(Zone::Graveyard, names::SWAMP, 1),
            ME.has(Zone::Hand, names::MOUNTAIN, 1),
            ME.casts(BEARS),
            Resolve,
            stack(0),
            ME.controls(BEARS, 2),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Declining Irreverent Gremlin's discard lets the next Grizzly Bears trigger it")
        .battlefield(
            P0,
            &[
                GREMLIN,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[BEARS, BEARS, names::SWAMP, names::ISLAND])
        .library(P0, &[names::MOUNTAIN, names::ISLAND, names::PLAINS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.no(),
            ME.has_cards(Zone::Hand, 3),
            ME.casts(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks(names::SWAMP),
            ME.has(Zone::Graveyard, names::SWAMP, 1),
            ME.has(Zone::Hand, names::MOUNTAIN, 1),
        ]),
    Scenario::new("Irreverent Gremlin loots again the next turn")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[GREMLIN, names::FOREST, names::FOREST])
        .hand(P0, &[BEARS, BEARS, names::SWAMP])
        .library(
            P0,
            &[names::MOUNTAIN, names::ISLAND, names::PLAINS, names::SWAMP],
        )
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks(names::SWAMP),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.picks(names::MOUNTAIN),
            ME.has(Zone::Graveyard, names::MOUNTAIN, 1),
        ]),
    Scenario::new(
        "Grizzly Bears grown past power 2 after it enters still lets Irreverent Gremlin loot",
    )
    .interaction(&[names::GIANT_GROWTH])
    .battlefield(P0, &[GREMLIN, names::FOREST, names::FOREST, names::FOREST])
    .hand(P0, &[BEARS, names::GIANT_GROWTH, names::SWAMP])
    .library(P0, &[names::MOUNTAIN, names::ISLAND])
    .actions(&[
        ME.casts(BEARS),
        Resolve,
        stack(1),
        ME.casts(names::GIANT_GROWTH),
        ME.targets(BEARS),
        Resolve,
        ME.pt(BEARS, 5, 5),
        Resolve,
        ME.yes(),
        ME.has(Zone::Graveyard, names::SWAMP, 1),
        ME.has(Zone::Hand, names::MOUNTAIN, 1),
    ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GREMLIN, LOOT)];
