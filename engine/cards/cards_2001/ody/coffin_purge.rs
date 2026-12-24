// Generated from the card store by `just card header`: notes go below the end marker.
//! Coffin Purge {B}
//! Instant
//!
//! Exile target card from a graveyard.
//! Flashback {B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 401c8e93a73e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoffinPurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&exile(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{B}"),
        parts: &[],
    }])
    .card();
