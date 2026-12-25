// Generated from the card store by `just card header`: notes go below the end marker.
//! Beloved Chaplain {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! Protection from creatures
// End of the generated card header.
// Provisional (unread 3157ab764cae, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelovedChaplain
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Types(Types::CREATURE),
        ))],
    })])
    .card();
