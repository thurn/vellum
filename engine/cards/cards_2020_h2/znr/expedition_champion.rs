// Generated from the card store by `just card header`: notes go below the end marker.
//! Expedition Champion {2}{R}
//! Creature — Human Warrior, 2/3
//!
//! This creature gets +2/+0 as long as you control another Warrior.
// End of the generated card header.
// Provisional (unread fa0b10f51ff6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExpeditionChampion
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Warrior),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
