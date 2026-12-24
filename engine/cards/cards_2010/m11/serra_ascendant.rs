// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Ascendant {W}
//! Creature — Human Monk, 1/1
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! As long as you have 30 or more life, this creature gets +5/+5 and has flying.
// End of the generated card header.
// Provisional (unread 0d77b5703b87, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraAscendant
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(30),
        )),
        modifications: &[
            Modification::ModifyPt(5, 5),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .card();
