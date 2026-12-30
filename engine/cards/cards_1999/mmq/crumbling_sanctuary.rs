// Generated from the card store by `just card header`: notes go below the end marker.
//! Crumbling Sanctuary {5}
//! Artifact
//!
//! If damage would be dealt to a player, that player exiles that many cards from the top of their
//! library instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

/// "If damage would be dealt to a player".
const TO_A_PLAYER: &DamageMatch = &DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Players(Players::EachPlayer)),
    combat: None,
};

pub static CARD: CardDef = Printed::CrumblingSanctuary
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(TO_A_PLAYER),
        rewrite: Rewrite::InsteadDamagedPlayerExiles,
        ..Replacement::NONE
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
