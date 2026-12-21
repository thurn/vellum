// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidy Conclusion {3}{B}{B}
//! Instant
//!
//! Destroy target creature. You gain 1 life for each artifact you control.
// End of the generated card header.
// Phase draft 06dcc7f63e41: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidyConclusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            Effect::GainLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ]))])
    .card();
