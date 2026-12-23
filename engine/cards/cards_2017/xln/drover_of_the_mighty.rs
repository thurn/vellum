// Generated from the card store by `just card header`: notes go below the end marker.
//! Drover of the Mighty {1}{G}
//! Creature — Human Druid, 1/1
//!
//! This creature gets +2/+2 as long as you control a Dinosaur.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Phase draft 7a513b7e6c5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DroverOfTheMighty
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Dinosaur),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
