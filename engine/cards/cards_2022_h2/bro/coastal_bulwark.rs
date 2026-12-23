// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastal Bulwark {2}
//! Artifact Creature — Wall, 1/3
//!
//! Defender
//! This creature gets +2/+0 as long as you control an Island.
//! {2}, {T}: Surveil 1. (Look at the top card of your library. You may put that card into your
//! graveyard.)
// End of the generated card header.
// Phase draft 0d5186969585: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastalBulwark
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&surveil(you(), 1)),
    ])
    .card();
