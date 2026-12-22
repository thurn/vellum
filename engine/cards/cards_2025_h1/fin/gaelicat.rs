// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaelicat {2}{W}
//! Creature — Cat, 1/3
//!
//! Flying, vigilance
//! As long as you control two or more artifacts, this creature gets +2/+0.
// End of the generated card header.
// Phase draft a08b6e1666e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gaelicat
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
