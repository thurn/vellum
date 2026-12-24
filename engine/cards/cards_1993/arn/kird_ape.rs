// Generated from the card store by `just card header`: notes go below the end marker.
//! Kird Ape {R}
//! Creature — Ape, 1/1
//!
//! This creature gets +1/+2 as long as you control a Forest.
// End of the generated card header.
// Provisional (unread 7cd37aa22e25, rulings, ui): `just set debt` says what is left to settle.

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
