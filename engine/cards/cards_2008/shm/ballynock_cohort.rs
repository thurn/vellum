// Generated from the card store by `just card header`: notes go below the end marker.
//! Ballynock Cohort {2}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! First strike
//! This creature gets +1/+1 as long as you control another white creature.
// End of the generated card header.
// Phase draft 40863b28d5a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BallynockCohort
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::WHITE),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
