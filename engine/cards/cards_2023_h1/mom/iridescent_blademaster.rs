// Generated from the card store by `just card header`: notes go below the end marker.
//! Iridescent Blademaster {1}{G}
//! Creature — Elf Warrior, 2/2
//!
//! {3}{G}: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 006f195a2b9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IridescentBlademaster
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
