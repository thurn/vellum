// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerial Engineer {2}{W}{U}
//! Creature — Human Artificer, 2/4
//!
//! As long as you control an artifact, this creature gets +2/+0 and has flying.
// End of the generated card header.
// Provisional (unread b76952a2dcc0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerialEngineer
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::FLYING),
        ],
    })])
    .card();
