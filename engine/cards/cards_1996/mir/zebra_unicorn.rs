// Generated from the card store by `just card header`: notes go below the end marker.
//! Zebra Unicorn {2}{G}{W}
//! Creature — Unicorn, 2/2
//!
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Provisional (unread e6be8fbfc324, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZebraUnicorn
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
