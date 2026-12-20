// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Offering {4}{B}{B}
//! Sorcery
//!
//! Destroy target nonblack creature. You gain 3 life.
// End of the generated card header.
// Phase draft 53f20a22d9a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkOffering
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
