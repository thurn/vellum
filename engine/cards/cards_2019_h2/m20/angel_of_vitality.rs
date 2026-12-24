// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Vitality {2}{W}
//! Creature — Angel, 2/2
//!
//! Flying
//! If you would gain life, you gain that much life plus 1 instead.
//! This creature gets +2/+2 as long as you have 25 or more life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfVitality
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::plus_life_gained(Players::You, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(25),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
