// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampaging Soulrager {2}{R}
//! Creature — Spirit, 1/4
//!
//! This creature gets +3/+0 as long as there are two or more unlocked doors among Rooms you
//! control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ROOMS_YOU_CONTROL: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Room), yours()]));

pub static CARD: CardDef = Printed::RampagingSoulrager
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::UnlockedDoors(&ROOMS_YOU_CONTROL),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[Modification::ModifyPt(3, 0)],
    })])
    .card();
