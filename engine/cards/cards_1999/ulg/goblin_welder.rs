// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Welder {R}
//! Creature — Goblin Artificer, 1/1
//!
//! {T}: Choose target artifact a player controls and target artifact card in that player's
//! graveyard. If both targets are still legal as this ability resolves, that player simultaneously
//! sacrifices the artifact and returns the artifact card to the battlefield.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinWelder.card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
