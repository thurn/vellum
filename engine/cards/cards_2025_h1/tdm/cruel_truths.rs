// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Truths {3}{B}
//! Instant
//!
//! Surveil 2, then draw two cards. You lose 2 life. (To surveil 2, look at the top two cards of
//! your library, then put any number of them into your graveyard and the rest on top of your
//! library in any order.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelTruths
    .abilities(&[Ability::spell().effect(&sequence(&[
        surveil(you(), 2),
        draw(you(), 2),
        lose_life(you(), 2),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
