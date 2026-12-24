// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of the Honored Dead {5}{W}{W}
//! Creature — Spirit, 3/5
//!
//! Flying
//! Whenever this creature is dealt damage, you gain that much life.
//! Soulshift 6 (When this creature dies, you may return target Spirit card with mana value 6 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 2d259a771adb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfTheHonoredDead
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
        Ability::soulshift(6),
    ])
    .card();
