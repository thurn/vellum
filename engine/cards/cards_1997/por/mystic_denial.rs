// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Denial {1}{U}{U}
//! Instant
//!
//! Counter target creature or sorcery spell.
// End of the generated card header.
// Phase draft 2770076893a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticDenial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::SORCERY),
            ]),
        ))
        .effect(&counter(target()))])
    .card();
