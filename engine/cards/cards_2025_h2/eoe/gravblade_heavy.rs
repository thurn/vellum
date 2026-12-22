// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravblade Heavy {3}{B}
//! Creature — Human Soldier, 3/4
//!
//! As long as you control an artifact, this creature gets +1/+0 and has deathtouch.
// End of the generated card header.
// Phase draft 17f7e46bf492: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravbladeHeavy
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
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::DEATHTOUCH),
        ],
    })])
    .card();
