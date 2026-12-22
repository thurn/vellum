// Generated from the card store by `just card header`: notes go below the end marker.
//! Spite {3}{U}
//! Instant
//!
//! Counter target noncreature spell.
//!
//! Malice {3}{B}
//! Instant
//!
//! Destroy target nonblack creature. It can't be regenerated.
// End of the generated card header.
// Phase draft 833f98544938: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SpiteMalice,
    PrintedShape::Spite,
    &[
        Printed::Spite.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&counter(target()))]),
        Printed::Malice.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy_without_regeneration(target()))]),
    ],
);
