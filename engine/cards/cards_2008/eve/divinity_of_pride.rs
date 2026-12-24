// Generated from the card store by `just card header`: notes go below the end marker.
//! Divinity of Pride {W/B}{W/B}{W/B}{W/B}{W/B}
//! Creature — Spirit Avatar, 4/4
//!
//! Flying, lifelink
//! This creature gets +4/+4 as long as you have 25 or more life.
// End of the generated card header.
// Provisional (unread 03ce8971986d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivinityOfPride
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(25),
        )),
        modifications: &[Modification::ModifyPt(4, 4)],
    })])
    .card();
