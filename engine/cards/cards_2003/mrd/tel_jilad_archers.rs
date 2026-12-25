// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Archers {4}{G}
//! Creature — Elf Archer, 2/4
//!
//! Reach (This creature can block creatures with flying.)
//! Protection from artifacts
// End of the generated card header.
// Provisional (unread cc44e05b2202, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelJiladArchers
    .keywords(Keywords::REACH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Types(Types::ARTIFACT),
        ))],
    })])
    .card();
