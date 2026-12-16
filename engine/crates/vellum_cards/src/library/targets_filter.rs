//! A cast trigger whose spell is one that targets the trigger's source ([CR 115.9b]): "An
//! object that looks for a '[spell or ability] that targets [something]' checks the current
//! state of that spell or ability's targets."
//!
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

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(names::GNARLBACK_RHINO, TARGETS_THIS)];
