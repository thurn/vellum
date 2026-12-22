// Generated from the card store by `just card header`: notes go below the end marker.
//! Konda's Hatamoto {1}{W}
//! Creature — Human Samurai, 1/2
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! As long as you control a legendary Samurai, this creature gets +1/+2 and has vigilance.
//! (Attacking doesn't cause this creature to tap.)
// End of the generated card header.
// Phase draft b8f9e6630f5b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KondasHatamoto
    .abilities(&[
        Ability::bushido(1),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Samurai),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[
                Modification::ModifyPt(1, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
    ])
    .card();
