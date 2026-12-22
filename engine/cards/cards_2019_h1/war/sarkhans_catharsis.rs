// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan's Catharsis {4}{R}
//! Instant
//!
//! Sarkhan's Catharsis deals 5 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft f8ce9678086b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarkhansCatharsis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(5))])
    .card();
