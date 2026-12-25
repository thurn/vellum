// Generated from the card store by `just card header`: notes go below the end marker.
//! Water Wurm {U}
//! Creature — Wurm, 1/1
//!
//! This creature gets +0/+1 as long as an opponent controls an Island.
// End of the generated card header.
// Provisional (unread d7b58b8b7888, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterWurm
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(0, 1)],
    })])
    .card();
