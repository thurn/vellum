// Generated from the card store by `just card header`: notes go below the end marker.
//! Call to Glory {1}{W}
//! Instant
//!
//! Untap all creatures you control. Samurai creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 96c5449362e9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallToGlory
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Untap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Samurai),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
