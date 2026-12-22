// Generated from the card store by `just card header`: notes go below the end marker.
//! Nullify {U}{U}
//! Instant
//!
//! Counter target creature or Aura spell.
// End of the generated card header.
// Phase draft e18d9cc37231: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nullify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Aura),
            ]),
        ))
        .effect(&counter(target()))])
    .card();
