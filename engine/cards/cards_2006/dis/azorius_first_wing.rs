// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius First-Wing {W}{U}
//! Creature — Griffin, 2/2
//!
//! Flying, protection from enchantments
// End of the generated card header.
// Provisional (unread 0cd596537a4e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzoriusFirstWing
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Types(Types::ENCHANTMENT),
        ))],
    })])
    .card();
