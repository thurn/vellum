// Generated from the card store by `just card header`: notes go below the end marker.
//! Expunge {2}{B}
//! Instant
//!
//! Destroy target nonartifact, nonblack creature. It can't be regenerated.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft cc34511c37f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Expunge
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Types(Types::ARTIFACT)),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy_without_regeneration(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
