// Generated from the card store by `just card header`: notes go below the end marker.
//! Aegis Angel {4}{W}{W}
//! Creature — Angel, 5/5
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! When this creature enters, another target permanent gains indestructible for as long as you
//! control this creature. (Effects that say "destroy" don't destroy it. A creature with
//! indestructible can't be destroyed by damage.)
// End of the generated card header.
// Phase draft 51d511ae9605: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AegisAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any).other())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::WhileSource(SourceBound::YOU_CONTROL),
        ))])
    .card();
