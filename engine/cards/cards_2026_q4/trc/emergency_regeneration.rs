// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergency Regeneration {1}{W}
//! Instant
//!
//! Artifacts you control gain hexproof and indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 31b79cef6f65, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmergencyRegeneration
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        &[Modification::AddKeywords(
            Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
