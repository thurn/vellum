// Generated from the card store by `just card header`: notes go below the end marker.
//! Voidslime {G}{U}{U}
//! Instant
//!
//! Counter target spell, activated ability, or triggered ability. (Mana abilities can't be
//! targeted.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Voidslime
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell_or_ability())
        .effect(&counter(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
