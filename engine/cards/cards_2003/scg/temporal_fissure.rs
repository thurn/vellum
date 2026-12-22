// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Fissure {4}{U}
//! Sorcery
//!
//! Return target permanent to its owner's hand.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose
//! new targets for the copies.)
// End of the generated card header.
// Phase draft 334d2488409d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalFissure
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&return_to_hand(target())),
        Ability::storm(),
    ])
    .card();
