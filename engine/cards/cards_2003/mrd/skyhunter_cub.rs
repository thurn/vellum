// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyhunter Cub {2}{W}
//! Creature — Cat Knight, 2/2
//!
//! As long as this creature is equipped, it gets +1/+1 and has flying.
// End of the generated card header.
// Provisional (unread 70fc01a13097, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyhunterCub
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .card();
