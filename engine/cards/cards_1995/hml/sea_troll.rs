// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Troll {2}{U}
//! Creature — Troll, 2/1
//!
//! {U}: Regenerate this creature. Activate only if this creature blocked or was blocked by a blue
//! creature this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaTroll
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .only_if(&Condition::Is(
            Objects::This,
            Filter::BlockedOrBlockedByMatchingThisTurn(&Filter::All(&[
                creature(),
                Filter::Colors(Colors::BLUE),
            ])),
        ))
        .effect(&regenerate(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
