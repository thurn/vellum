// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonin Abunas {3}{W}
//! Creature — Cat Cleric, 2/5
//!
//! Artifacts you control have hexproof. (They can't be the targets of spells or abilities your
//! opponents control.)
// End of the generated card header.
// Provisional (unread 97ddaa3cb2af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeoninAbunas
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })])
    .card();
