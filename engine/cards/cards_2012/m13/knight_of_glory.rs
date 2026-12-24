// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Glory {1}{W}
//! Creature — Human Knight, 2/1
//!
//! Protection from black (This creature can't be blocked, targeted, dealt damage, or enchanted by
//! anything black.)
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
// End of the generated card header.
// Provisional (unread ae351554f591, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfGlory
    .abilities(&[
        Ability::exalted(),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
    ])
    .card();
