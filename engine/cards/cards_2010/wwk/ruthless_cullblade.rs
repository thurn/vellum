// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Cullblade {1}{B}
//! Creature — Vampire Warrior, 2/1
//!
//! This creature gets +2/+1 as long as an opponent has 10 or less life.
// End of the generated card header.
// Provisional (unread eafea9efc61f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuthlessCullblade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Fewest(Players::EachOpponent, &Amount::Life(Players::You)),
            Comparison::AtMost,
            Amount::Fixed(10),
        )),
        modifications: &[Modification::ModifyPt(2, 1)],
    })])
    .card();
