// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Aether {2}{B}{B}
//! Enchantment
//!
//! Whenever a creature enters, its controller sacrifices a creature or land of their choice.
// End of the generated card header.
// Provisional (unread a01b20db3e66, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaintedAether
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&sacrifice_chosen(
        controller_of(that_card()),
        Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        1,
    ))])
    .card();
