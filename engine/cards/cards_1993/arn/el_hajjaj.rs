// Generated from the card store by `just card header`: notes go below the end marker.
//! El-Hajjâj {1}{B}{B}
//! Creature — Human Wizard, 1/1
//!
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Provisional (unread d7eb2f5e2281, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElHajjaj
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
