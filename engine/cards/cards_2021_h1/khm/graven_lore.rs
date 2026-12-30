// Generated from the card store by `just card header`: notes go below the end marker.
//! Graven Lore {3}{U}{U}
//! Snow Instant
//!
//! Scry X, where X is the amount of {S} spent to cast this spell, then draw three cards. ({S} is
//! mana from a snow source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravenLore
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Scry {
            player: you(),
            count: Amount::Paid(PaidAmount::SnowManaSpent),
        },
        draw(you(), 3),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
