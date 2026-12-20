// Generated from the card store by `just card header`: notes go below the end marker.
//! Stream of Acid {2}{B}{B}
//! Sorcery
//!
//! Destroy target land or nonblack creature.
// End of the generated card header.
// Phase draft cf678435ca43: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StreamOfAcid
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::LAND),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
