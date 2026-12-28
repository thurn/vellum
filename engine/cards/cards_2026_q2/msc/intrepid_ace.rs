// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Ace {R}
//! Creature — Human Pilot, 2/1
//!
//! This creature gets +2/+0 as long as it isn't attacking or blocking.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrepidAce
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Not(&Condition::Is(
            Objects::This,
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
        ))),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
