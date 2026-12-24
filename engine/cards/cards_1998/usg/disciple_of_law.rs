// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Law {1}{W}
//! Creature — Human Cleric, 1/2
//!
//! Protection from red
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread aa0b7cdeefd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfLaw
    .abilities(&[
        Ability::cycling(mana("{2}")),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
    ])
    .card();
