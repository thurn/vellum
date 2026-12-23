// Generated from the card store by `just card header`: notes go below the end marker.
//! Exalted Sunborn {3}{W}{W}
//! Creature — Angel Wizard, 4/5
//!
//! Flying, lifelink
//! If one or more tokens would be created under your control, twice that many of those tokens are
//! created instead.
//! Warp {1}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExaltedSunborn
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::replacing(&Replacement::tokens_created(
        Players::You,
        Rewrite::Multiply(2),
    ))])
    .casting(&[CastingOption::warp(mana("{1}{W}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
