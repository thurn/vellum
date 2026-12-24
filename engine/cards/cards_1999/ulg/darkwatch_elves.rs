// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkwatch Elves {2}{G}
//! Creature — Elf, 2/2
//!
//! Protection from black
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread c6427a8bd4c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkwatchElves
    .abilities(&[
        Ability::cycling(mana("{2}")),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
    ])
    .card();
