// Generated from the card store by `just card header`: notes go below the end marker.
//! God-Pharaoh's Faithful {W}
//! Creature — Human Wizard, 0/4
//!
//! Whenever you cast a blue, black, or red spell, you gain 1 life.
// End of the generated card header.
// Provisional (unread 449528beb7cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GodPharaohsFaithful
    .abilities(&[Ability::triggered(
        &const {
            Trigger::casts(
                Players::You,
                Filter::Colors(Colors::BLUE.union(Colors::BLACK).union(Colors::RED)),
            )
        },
    )
    .effect(&gain_life(you(), 1))])
    .card();
