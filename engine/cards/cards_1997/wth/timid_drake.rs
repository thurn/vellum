// Generated from the card store by `just card header`: notes go below the end marker.
//! Timid Drake {2}{U}
//! Creature — Drake, 3/3
//!
//! Flying
//! When another creature enters, return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 768729d6a819, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimidDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&return_to_hand(this()))])
    .card();
