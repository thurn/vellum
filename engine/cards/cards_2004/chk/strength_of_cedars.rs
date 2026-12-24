// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of Cedars {4}{G}
//! Instant — Arcane
//!
//! Target creature gets +X/+X until end of turn, where X is the number of lands you control.
// End of the generated card header.
// Phase draft e6cea0ba4aeb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthOfCedars
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
