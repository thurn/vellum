// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrapyard Mongrel {3}{R}
//! Creature — Dog, 3/3
//!
//! As long as you control an artifact, this creature gets +2/+0 and has trample. (It can deal
//! excess combat damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread 7b27e18c78e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrapyardMongrel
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
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
