//! Monstrosity ([CR 701.37](https://yawgatog.com/resources/magic-rules/#R70137)).

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const COLOSSUS: &str = names::ARBOR_COLOSSUS;
const FLIER: &str = props::FLIER.card;
const VANILLA: &str = props::VANILLA.card;

/// Monstrosity puts its counters on the creature and makes it monstrous, which triggers its
/// "becomes monstrous" ability ([CR 701.37a]): "'Monstrosity N' means 'If this permanent isn't
/// monstrous, put N +1/+1 counters on it and it becomes monstrous.'" A second activation finds
/// it monstrous already, so it gets no counters and nothing triggers.
///
/// [CR 701.37a]: https://yawgatog.com/resources/magic-rules/#R70137a
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("A creature becomes monstrous once and triggers once")
        .battlefield(
            P0,
            &[
                COLOSSUS,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[FLIER, VANILLA])
        .actions(&[
            ME.monstrous(COLOSSUS, false),
            ME.activates(COLOSSUS, 0),
            Resolve,
            Resolve,
            ME.monstrous(COLOSSUS, true),
            ME.counters(COLOSSUS, CounterKind::PlusOne, 3),
            ME.pt(COLOSSUS, 9, 9),
            THEM.controls(FLIER, 0),
            THEM.controls(VANILLA, 1),
            THEM.has(Zone::Graveyard, FLIER, 1),
            ME.activates(COLOSSUS, 0),
            Resolve,
            stack(0),
            ME.counters(COLOSSUS, CounterKind::PlusOne, 3),
            THEM.controls(VANILLA, 1),
        ]),
    Scenario::new("Arbor Colossus cannot become monstrous after leaving the battlefield")
        .battlefield(P0, &[COLOSSUS, VANILLA])
        .permanents(P0, &[Permanent::new(names::FOREST); 6])
        .battlefield(P1, &[FLIER, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P1, &[props::REMOVAL.card])
        .actions(&[
            ME.activates(COLOSSUS, 0),
            THEM.casts(props::REMOVAL.card),
            THEM.targets(COLOSSUS),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.has(Zone::Hand, COLOSSUS, 1),
            stack(0),
            THEM.controls(FLIER, 1),
        ]),
    Scenario::new("Arbor Colossus stays monstrous while Dress Down removes its abilities")
        .interaction(&[names::DRESS_DOWN])
        .battlefield(P0, &[COLOSSUS, names::ISLAND, names::ISLAND])
        .permanents(P0, &[Permanent::new(names::FOREST); 6])
        .hand(P0, &[names::DRESS_DOWN])
        .library(P0, &[names::FOREST])
        .actions(&[
            ME.activates(COLOSSUS, 0),
            Resolve,
            ME.monstrous(COLOSSUS, true),
            ME.casts(names::DRESS_DOWN),
            Resolve,
            Resolve,
            ME.controls(names::DRESS_DOWN, 1),
            ME.monstrous(COLOSSUS, true),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(names::ARBOR_COLOSSUS, SCENARIOS)];
