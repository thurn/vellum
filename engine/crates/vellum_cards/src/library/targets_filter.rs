//! A cast trigger whose spell is one that targets the trigger's source ([CR 115.9b]): "An
//! object that looks for a '[spell or ability] that targets [something]' checks the current
//! state of that spell or ability's targets."
//!
//! Also an effect on the creatures of a player the spell targets, settled as it resolves
//! ([CR 611.2c]).
//!
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
//! [CR 115.9b]: https://yawgatog.com/resources/magic-rules/#R1159b

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const OTHER: &str = props::VANILLA.card;

/// Gnarlback Rhino's "Whenever you cast a spell that targets this creature, draw a card"
/// triggers for Giant Growth on it, and not for Giant Growth on another creature.
pub const TARGETS_THIS: &[Scenario] = &[
    Scenario::new("Gnarlback Rhino draws a card when Giant Growth targets it")
        .interaction(&[names::GIANT_GROWTH])
        .battlefield(P0, &[names::GNARLBACK_RHINO, OTHER, names::FOREST])
        .hand(P0, &[names::GIANT_GROWTH])
        .actions(&[
            ME.casts(names::GIANT_GROWTH),
            ME.targets(names::GNARLBACK_RHINO),
            // The trigger resolves first and draws the library's one Island.
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
            Resolve,
            ME.pt(names::GNARLBACK_RHINO, 7, 7),
        ]),
    Scenario::new("Gnarlback Rhino draws nothing when Giant Growth targets another creature")
        .interaction(&[names::GIANT_GROWTH])
        .battlefield(P0, &[names::GNARLBACK_RHINO, OTHER, names::FOREST])
        .hand(P0, &[names::GIANT_GROWTH])
        .actions(&[
            ME.casts(names::GIANT_GROWTH),
            ME.targets(OTHER),
            Resolve,
            ME.pt(OTHER, 5, 4),
            ME.has_cards(Zone::Hand, 0),
        ]),
    // "Targets", not "targets only": a spell with two different targets, one of them the
    // Rhino, triggers it.
    Scenario::new("Gnarlback Rhino draws a card when Prey Upon targets it and another creature")
        .interaction(&[names::PREY_UPON])
        .battlefield(P0, &[names::GNARLBACK_RHINO, names::FOREST])
        .hand(P0, &[names::PREY_UPON])
        .battlefield(P1, &[OTHER])
        .actions(&[
            // The Rhino is the only creature of mine and the Elk the only other, so Prey Upon
            // takes both without asking.
            ME.casts(names::PREY_UPON),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
            Resolve,
            THEM.has(Zone::Graveyard, OTHER, 1),
        ]),
];

/// "Creatures target player controls get +2/+0 until end of turn." reads the spell's second
/// target, which need not control the first, and changes the creatures that player controls as
/// the spell resolves and no later ones ([CR 611.2c]): "the set of objects it affects is
/// determined when that continuous effect begins."
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
pub const CREATURES_OF_A_TARGET_PLAYER: &[Scenario] = &[
    Scenario::new("one player's creature is targeted and the other player's creatures get +2/+0")
        .battlefield(
            P0,
            &[
                props::GREEN_CREATURE.card,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .battlefield(P1, &[OTHER])
        .hand(
            P0,
            &[names::HOW_TO_START_A_RIOT, props::COLORLESS_CREATURE.card],
        )
        .actions(&[
            ME.casts(names::HOW_TO_START_A_RIOT),
            ME.targets(OTHER),
            ME.targets_player(ME),
            Resolve,
            ME.pt(props::GREEN_CREATURE.card, 4, 2),
            THEM.pt(OTHER, 2, 1),
            ME.casts(props::COLORLESS_CREATURE.card),
            Resolve,
            ME.pt(props::COLORLESS_CREATURE.card, 0, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::GNARLBACK_RHINO, TARGETS_THIS),
    (names::HOW_TO_START_A_RIOT, CREATURES_OF_A_TARGET_PLAYER),
];
