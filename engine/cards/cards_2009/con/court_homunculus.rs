// Generated from the card store by `just card header`: notes go below the end marker.
//! Court Homunculus {W}
//! Artifact Creature — Homunculus, 1/1
//!
//! This creature gets +1/+1 as long as you control another artifact.
// End of the generated card header.
// Provisional (unread 012c2c7ddac4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CourtHomunculus
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
