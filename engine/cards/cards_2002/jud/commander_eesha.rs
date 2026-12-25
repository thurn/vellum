// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander Eesha {2}{W}{W}
//! Legendary Creature — Bird Soldier, 2/4
//!
//! Flying, protection from creatures
// End of the generated card header.
// Provisional (unread b7d91cc737aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommanderEesha
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Types(Types::CREATURE),
        ))],
    })])
    .card();
