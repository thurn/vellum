// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Sands {3}{R}{R}
//! Enchantment
//!
//! Whenever a creature dies, that creature's controller sacrifices a land of their choice.
// End of the generated card header.
// Provisional (unread d0ebe97edce9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningSands
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&sacrifice_chosen(
        controller_of(that_card()),
        Filter::Types(Types::LAND),
        1,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
