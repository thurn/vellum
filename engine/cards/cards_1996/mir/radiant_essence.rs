// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Essence {1}{G}{W}
//! Creature — Spirit, 2/3
//!
//! This creature gets +1/+2 as long as an opponent controls a black permanent.
// End of the generated card header.
// Provisional (unread 64611aac3417, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantEssence
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Whose(&Players::EachOpponent),
                    Filter::Colors(Colors::BLACK),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 2)],
    })])
    .card();
