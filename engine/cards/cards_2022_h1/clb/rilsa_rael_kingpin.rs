// Generated from the card store by `just card header`: notes go below the end marker.
//! Rilsa Rael, Kingpin {3}{U}{B}
//! Legendary Creature — Human Rogue, 2/5
//!
//! Deathtouch
//! When Rilsa Rael enters, you take the initiative.
//! Whenever you attack, target attacking creature gains deathtouch until end of turn. If you've
//! completed a dungeon, that creature also gets +5/+0 and gains first strike and menace until end
//! of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RilsaRaelKingpin
    .keywords(Keywords::DEATHTOUCH)
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
