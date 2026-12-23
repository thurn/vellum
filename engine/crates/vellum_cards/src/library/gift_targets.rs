//! A spell that has other targets when its gift was promised
//! ([CR 601.2c](https://yawgatog.com/resources/magic-rules/#R6012c)): "Similarly, a spell may
//! require alternative targets only if an alternative or additional cost was chosen for it."
//! Into the Flood Maw returns a creature, and with its gift promised a nonland permanent.

use vellum_card::{Castings, FaceIx};
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{Resolve, THEM};

use crate::names;
use crate::tokens::FISH_TOKEN;

const MAW: &str = names::INTO_THE_FLOOD_MAW;

/// Into the Flood Maw cast with its gift promised.
const PROMISED: Action = Action::Cast {
    player: P0,
    card: MAW,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// With only a noncreature permanent to aim at, the spell can be cast only with the gift.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Into the Flood Maw promised returns an artifact and gives a tapped Fish")
            .interaction(&[names::MANA_CRYPT])
            .hand(P0, &[MAW])
            .battlefield(P0, &[names::ISLAND])
            .battlefield(P1, &[names::MANA_CRYPT])
            .actions(&[
                PROMISED,
                Resolve,
                THEM.controls(names::MANA_CRYPT, 0),
                THEM.has(Zone::Hand, names::MANA_CRYPT, 1),
                THEM.controls(FISH_TOKEN, 1),
                THEM.tapped(FISH_TOKEN, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(names::INTO_THE_FLOOD_MAW, SCENARIOS)];
