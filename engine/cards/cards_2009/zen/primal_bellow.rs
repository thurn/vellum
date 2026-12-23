// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Bellow {G}
//! Instant
//!
//! Target creature gets +1/+1 until end of turn for each Forest you control.
// End of the generated card header.
// Phase draft 0643cd10caa2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimalBellow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]))),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
