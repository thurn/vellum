// Generated from the card store by `just card header`: notes go below the end marker.
//! Gearsmith Guardian {5}
//! Artifact Creature — Construct, 3/5
//!
//! This creature gets +2/+0 as long as you control a blue creature.
// End of the generated card header.
// Provisional (unread 9925d05485d6, rulings, ui): `just set debt` says what is left to settle.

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
