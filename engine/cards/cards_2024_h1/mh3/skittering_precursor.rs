// Generated from the card store by `just card header`: notes go below the end marker.
//! Skittering Precursor {2}{R}
//! Creature — Eldrazi Drone, 3/3
//!
//! Devoid (This card has no color.)
//! Menace
//! Whenever you sacrifice a nontoken permanent, create a 0/1 colorless Eldrazi Spawn creature token
//! with "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef = Printed::SkitteringPrecursor
    .keywords(Keywords::DEVOID.union(Keywords::MENACE))
    .abilities(&[Ability::triggered(
        &const {
            Trigger::sacrifices(
                Players::You,
                vellum_card::Subject::A(Filter::Not(&Filter::Token)),
            )
        },
    )
    .effect(&create_tokens(you(), &ELDRAZI_SPAWN, 1))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
