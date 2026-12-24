// Generated from the card store by `just card header`: notes go below the end marker.
//! Mire Kavu {3}{R}
//! Creature — Kavu, 3/2
//!
//! This creature gets +1/+1 as long as you control a Swamp.
// End of the generated card header.
// Provisional (unread 568bdfdbfd02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MireKavu
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
