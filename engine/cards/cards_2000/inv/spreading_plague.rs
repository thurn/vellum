// Generated from the card store by `just card header`: notes go below the end marker.
//! Spreading Plague {4}{B}
//! Enchantment
//!
//! Whenever a creature enters, destroy all other creatures that share a color with it. They can't
//! be regenerated.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpreadingPlague
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
    ))
    .effect(&destroy_without_regeneration(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::SharesColorWithObjects(&Objects::TriggeredOn),
        Filter::Not(&Filter::OneOf(&Objects::TriggeredOn)),
    ]))))])
    .card();
