// Generated from the card store by `just card header`: notes go below the end marker.
//! Jace's Phantasm {U}
//! Creature — Illusion, 1/1
//!
//! Flying
//! This creature gets +4/+4 as long as an opponent has ten or more cards in their graveyard.
// End of the generated card header.
// Provisional (unread b2dbf469f500, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JacesPhantasm
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&graveyard_of(&Players::You)),
            ),
            Comparison::AtLeast,
            Amount::Fixed(10),
        )),
        modifications: &[Modification::ModifyPt(4, 4)],
    })])
    .card();
