// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight of Infamy {1}{B}
//! Creature — Human Knight, 2/1
//!
//! Protection from white (This creature can't be blocked, targeted, dealt damage, or enchanted by
//! anything white.)
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
// End of the generated card header.
// Provisional (unread e57b9be4eff7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightOfInfamy
    .abilities(&[
        Ability::exalted(),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
    ])
    .card();
