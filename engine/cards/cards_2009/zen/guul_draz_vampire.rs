// Generated from the card store by `just card header`: notes go below the end marker.
//! Guul Draz Vampire {B}
//! Creature — Vampire Rogue, 1/1
//!
//! As long as an opponent has 10 or less life, this creature gets +2/+1 and has intimidate. (It
//! can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// End of the generated card header.
// Provisional (unread b46e0100aeb0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuulDrazVampire
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Fewest(Players::EachOpponent, &Amount::Life(Players::You)),
            Comparison::AtMost,
            Amount::Fixed(10),
        )),
        modifications: &[
            Modification::ModifyPt(2, 1),
            Modification::AddKeywords(Keywords::INTIMIDATE),
        ],
    })])
    .card();
