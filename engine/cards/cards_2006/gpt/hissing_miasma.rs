// Generated from the card store by `just card header`: notes go below the end marker.
//! Hissing Miasma {1}{B}{B}
//! Enchantment
//!
//! Whenever a creature attacks you, its controller loses 1 life.
// End of the generated card header.
// Provisional (unread de60be13eddb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HissingMiasma
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Attacks,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
            .attacking(Players::You)
        },
    )
    .effect(&lose_life(controller_of(that_card()), 1))])
    .card();
