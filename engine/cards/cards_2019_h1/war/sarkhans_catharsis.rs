// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan's Catharsis {4}{R}
//! Instant
//!
//! Sarkhan's Catharsis deals 5 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread f8ce9678086b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SarkhansCatharsis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(5))])
    .card();
