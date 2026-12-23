// Generated from the card store by `just card header`: notes go below the end marker.
//! Kird Ape {R}
//! Creature — Ape, 1/1
//!
//! This creature gets +1/+2 as long as you control a Forest.
// End of the generated card header.
// Phase draft 7cd37aa22e25: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KirdApe
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 2)],
    })])
    .card();
