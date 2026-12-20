// Generated from the card store by `just card header`: notes go below the end marker.
//! Minor Misstep {U}
//! Instant
//!
//! Counter target spell with mana value 1 or less.
// End of the generated card header.
// Phase draft ff7b1eecf908: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinorMisstep
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, mana_value_at_most(1)))
        .effect(&counter(target()))])
    .card();
