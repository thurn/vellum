// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Fallen {2}{G}{G}
//! Creature — Phyrexian Elf Warrior, 3/1
//!
//! Protection from artifacts
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
// End of the generated card header.
// Provisional (unread b0601fd13828, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelJiladFallen
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Types(Types::ARTIFACT),
        ))],
    })])
    .card();
