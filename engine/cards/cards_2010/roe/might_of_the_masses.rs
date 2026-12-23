// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of the Masses {G}
//! Instant
//!
//! Target creature gets +1/+1 until end of turn for each creature you control.
// End of the generated card header.
// Phase draft 42d4d91d5645: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightOfTheMasses
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
