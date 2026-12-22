// Generated from the card store by `just card header`: notes go below the end marker.
//! Gatebreaker Ram {2}{G}
//! Creature — Sheep, 2/2
//!
//! This creature gets +1/+1 for each Gate you control.
//! As long as you control two or more Gates, this creature has vigilance and trample.
// End of the generated card header.
// Phase draft 400929d3928d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatebreakerRam
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Gate),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Gate),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Gate),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::VIGILANCE.union(Keywords::TRAMPLE),
            )],
        }),
    ])
    .card();
