// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellgyre {2}{U}{U}
//! Instant
//!
//! Choose one —
//! • Counter target spell.
//! • Surveil 2, then draw two cards. (To surveil 2, look at the top two cards of your library, then
//! put any number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spellgyre
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&Effect::Counter(target()), &[TargetSpec::spell()]),
        Mode::new(&sequence(&[surveil(you(), 2), draw(you(), 2)]), &[]),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
