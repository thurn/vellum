// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Malice {1}{B}
//! Creature — Human Cleric, 1/2
//!
//! Protection from white
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 05fbab563d6a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfMalice
    .abilities(&[
        Ability::cycling(mana("{2}")),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
    ])
    .card();
