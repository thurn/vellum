// Generated from the card store by `just card header`: notes go below the end marker.
//! Horizon Drake {1}{U}{U}
//! Creature — Drake, 3/1
//!
//! Flying, protection from lands
// End of the generated card header.
// Provisional (unread 67057fa028b4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorizonDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Types(Types::LAND),
        ))],
    })])
    .card();
