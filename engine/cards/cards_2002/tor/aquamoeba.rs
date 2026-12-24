// Generated from the card store by `just card header`: notes go below the end marker.
//! Aquamoeba {1}{U}
//! Creature — Elemental Beast, 1/3
//!
//! Discard a card: Switch this creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (unread 1cfd2c446c42, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aquamoeba
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        )),
    ])
    .card();
