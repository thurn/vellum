// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheltering Light {W}
//! Instant
//!
//! Target creature gains indestructible until end of turn. Scry 1. (Damage and effects that say
//! "destroy" don't destroy the creature.)
// End of the generated card header.
// Phase draft dcdd01cf54ff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShelteringLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            scry(you(), 1),
        ]))])
    .card();
