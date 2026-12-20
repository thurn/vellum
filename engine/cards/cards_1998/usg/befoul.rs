// Generated from the card store by `just card header`: notes go below the end marker.
//! Befoul {2}{B}{B}
//! Sorcery
//!
//! Destroy target land or nonblack creature. It can't be regenerated.
// End of the generated card header.
// Phase draft 02349bfb669e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Befoul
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
        .effect(&destroy_without_regeneration(target()))])
    .card();
