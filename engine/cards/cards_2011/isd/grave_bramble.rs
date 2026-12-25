// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Bramble {1}{G}{G}
//! Creature — Plant, 3/4
//!
//! Defender, protection from Zombies
// End of the generated card header.
// Provisional (unread be67b3134c67, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraveBramble
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            SourceClass::Subtype(Subtype::Zombie),
        ))],
    })])
    .card();
