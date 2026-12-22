// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorpion Sentinel {1}{U}
//! Artifact Creature — Robot Scorpion, 1/4
//!
//! As long as you control seven or more lands, this creature gets +3/+0.
// End of the generated card header.
// Phase draft 11164d6293a3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorpionSentinel
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(3, 0)],
    })])
    .card();
