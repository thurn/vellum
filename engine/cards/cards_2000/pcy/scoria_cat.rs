// Generated from the card store by `just card header`: notes go below the end marker.
//! Scoria Cat {3}{R}{R}
//! Creature — Cat, 3/3
//!
//! This creature gets +3/+3 as long as you control no untapped lands.
// End of the generated card header.
// Provisional (unread 54550473b7b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScoriaCat
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Not(&Filter::Tapped),
                ]),
            }),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
        modifications: &[Modification::ModifyPt(3, 3)],
    })])
    .card();
