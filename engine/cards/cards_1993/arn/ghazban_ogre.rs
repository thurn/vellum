// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghazbán Ogre {G}
//! Creature — Ogre, 2/2
//!
//! At the beginning of your upkeep, if a player has more life than each other player, the player
//! with the most life gains control of this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::{A_PLAYER_HAS_MOST_LIFE, THE_PLAYER_WITH_MOST_LIFE};

pub static CARD: CardDef = Printed::GhazbanOgre
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&A_PLAYER_HAS_MOST_LIFE)
            .effect(&modify(
                this(),
                &[Modification::ControlBy(&THE_PLAYER_WITH_MOST_LIFE)],
                Duration::Indefinite,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
