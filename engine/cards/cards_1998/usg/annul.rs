// Generated from the card store by `just card header`: notes go below the end marker.
//! Annul {U}
//! Instant
//!
//! Counter target artifact or enchantment spell.
// End of the generated card header.
// Phase draft 1201209ad0e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Annul
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&counter(target()))])
    .card();
