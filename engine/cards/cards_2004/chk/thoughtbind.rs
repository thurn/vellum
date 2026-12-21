// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtbind {2}{U}
//! Instant
//!
//! Counter target spell with mana value 4 or less.
// End of the generated card header.
// Phase draft c82ce07fc7f7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thoughtbind
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, mana_value_at_most(4)))
        .effect(&counter(target()))])
    .card();
