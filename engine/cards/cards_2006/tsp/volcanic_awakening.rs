// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Awakening {4}{R}{R}
//! Sorcery
//!
//! Destroy target land.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Phase draft 643ce643360a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicAwakening
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&destroy(target())),
        Ability::storm(),
    ])
    .card();
