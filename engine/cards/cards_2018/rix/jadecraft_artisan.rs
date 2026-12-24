// Generated from the card store by `just card header`: notes go below the end marker.
//! Jadecraft Artisan {3}{G}
//! Creature — Merfolk Shaman, 3/3
//!
//! When this creature enters, target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 15788ee02216, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JadecraftArtisan
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
