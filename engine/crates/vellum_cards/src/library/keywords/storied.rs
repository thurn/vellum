//! Storied, which gives a player an enduring story
//! ([CR 702.195a](https://yawgatog.com/resources/magic-rules/#R702195a)).

use vellum_card::CounterKind;
use vellum_card::PlayerDesignation::EnduringStory;
use vellum_scenario::Permanent;
use vellum_scenario::prelude::{ME, P0, Resolve, Scenario, THEM};

use crate::names::{
    DARKSTEEL_CITADEL as CITADEL, HISTORY_OF_BENALIA as SAGA, MOUNTAIN, MOX_AMBER,
    ORI_KEEPER_OF_SONGS as ORI, PLAINS, SHATTER, SOL_RING,
};

pub const SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "The third artifact or legendary permanent gives an enduring story, which outlasts it",
    )
    .interaction(&[SOL_RING, CITADEL, SHATTER])
    .battlefield(
        P0,
        &[
            SOL_RING, CITADEL, PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN,
        ],
    )
    .hand(P0, &[ORI, SHATTER])
    .actions(&[
        ME.designation(EnduringStory, false),
        ME.casts(ORI),
        Resolve,
        ME.designation(EnduringStory, true),
        THEM.designation(EnduringStory, false),
        ME.pt(ORI, 4, 3),
        ME.casts(SHATTER),
        ME.targets(SOL_RING),
        Resolve,
        ME.designation(EnduringStory, true),
        ME.pt(ORI, 4, 3),
    ]),
    Scenario::new("A legendary artifact counts once toward an enduring story")
        .interaction(&[MOX_AMBER, CITADEL])
        .battlefield(P0, &[MOX_AMBER, ORI])
        .hand(P0, &[CITADEL])
        .actions(&[
            ME.designation(EnduringStory, false),
            ME.pt(ORI, 3, 3),
            ME.plays(CITADEL),
            ME.designation(EnduringStory, true),
            ME.pt(ORI, 4, 3),
        ]),
    Scenario::new("A Saga counts toward an enduring story once its controller has storied")
        .interaction(&[SAGA, CITADEL])
        .permanents(
            P0,
            &[
                Permanent::new(SAGA).counters(CounterKind::Lore, 1),
                Permanent::new(CITADEL),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
            ],
        )
        .hand(P0, &[ORI])
        .actions(&[
            ME.designation(EnduringStory, false),
            ME.casts(ORI),
            Resolve,
            ME.designation(EnduringStory, true),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ORI, SCENARIOS)];
