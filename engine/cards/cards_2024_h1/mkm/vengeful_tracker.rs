// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Tracker {1}{R}
//! Creature — Human Detective, 2/2
//!
//! Whenever an opponent sacrifices an artifact, this creature deals 2 damage to them.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulTracker
    .abilities(&[Ability::triggered(
        &const {
            Trigger::sacrifices(
                Players::EachOpponent,
                vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
            )
        },
    )
    .effect(&deal_damage_to(Players::ControllerOf(that_card()), 2))])
    .card();
