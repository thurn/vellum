// Generated from the card store by `just card header`: notes go below the end marker.
//! Ephemeral Shields {1}{W}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Target creature gains indestructible until end of turn. (Damage and effects that say "destroy"
//! don't destroy it.)
// End of the generated card header.
// Phase draft b64a617bf1d2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EphemeralShields
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))])
    .card();
