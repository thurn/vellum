// Generated from the card store by `just card header`: notes go below the end marker.
//! Warrior Angel {4}{W}{W}
//! Creature — Angel Warrior, 3/4
//!
//! Flying
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Provisional (unread e9df424c2f32, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarriorAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
