// Generated from the card store by `just card header`: notes go below the end marker.
//! Gearsmith Guardian {5}
//! Artifact Creature — Construct, 3/5
//!
//! This creature gets +2/+0 as long as you control a blue creature.
// End of the generated card header.
// Phase draft 9925d05485d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GearsmithGuardian
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::BLUE),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
