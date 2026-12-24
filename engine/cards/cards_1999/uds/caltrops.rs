// Generated from the card store by `just card header`: notes go below the end marker.
//! Caltrops {3}
//! Artifact
//!
//! Whenever a creature attacks, this artifact deals 1 damage to it.
// End of the generated card header.
// Provisional (unread 8910b97a2c55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Caltrops
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Attacks,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&Effect::DealDamage {
        to: Recipients::Permanents(that_card()),
        amount: Amount::Fixed(1),
    })])
    .card();
