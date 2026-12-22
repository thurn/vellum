// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid of the Spade {2}{G}
//! Creature — Rabbit Druid, 2/3
//!
//! As long as you control a token, this creature gets +2/+0 and has trample.
// End of the generated card header.
// Phase draft 03eb67549261: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DruidOfTheSpade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Token,
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(2, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
