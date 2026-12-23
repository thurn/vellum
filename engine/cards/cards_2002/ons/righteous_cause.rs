// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Cause {3}{W}{W}
//! Enchantment
//!
//! Whenever a creature attacks, you gain 1 life.
// End of the generated card header.
// Phase draft b75f3c49d5fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RighteousCause
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Attacks,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&gain_life(you(), 1))])
    .card();
