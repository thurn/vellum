// Generated from the card store by `just card header`: notes go below the end marker.
//! Poisonbelly Ogre {4}{B}
//! Creature — Ogre Warrior, 3/3
//!
//! Whenever another creature enters, its controller loses 1 life.
// End of the generated card header.
// Provisional (unread 3b0add5ca074, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PoisonbellyOgre
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&lose_life(controller_of(that_card()), 1))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
