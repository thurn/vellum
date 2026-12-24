// Generated from the card store by `just card header`: notes go below the end marker.
//! Command Subadjunct {W}
//! Artifact Creature — Borg, 2/1
//!
//! Artifact creatures you control have vigilance.
// End of the generated card header.
// Provisional (unread 86c2b4fc1bab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommandSubadjunct
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
