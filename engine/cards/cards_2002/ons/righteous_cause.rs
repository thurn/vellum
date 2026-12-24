// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Cause {3}{W}{W}
//! Enchantment
//!
//! Whenever a creature attacks, you gain 1 life.
// End of the generated card header.
// Provisional (unread b75f3c49d5fd, rulings, ui): `just set debt` says what is left to settle.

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
