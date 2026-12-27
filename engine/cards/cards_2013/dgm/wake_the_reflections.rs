// Generated from the card store by `just card header`: notes go below the end marker.
//! Wake the Reflections {W}
//! Sorcery
//!
//! Populate. (Create a token that's a copy of a creature token you control.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakeTheReflections
    .abilities(&[Ability::spell().effect(&populate())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAKE: &str = Card::WakeTheReflections;
    /// A standard creature token to copy.
    const CENTAUR_TOKEN: &str = "Centaur Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Wake the Reflections copies a creature token you control")
                .interaction(&[Card::VituGhaziGuildmage])
                .battlefield(P0, &[Card::VituGhaziGuildmage, Card::Plains])
                .permanents(P0, &[Permanent::token(CENTAUR_TOKEN)])
                .hand(P0, &[WAKE])
                .actions(&[ME.casts(WAKE), Resolve, ME.controls(CENTAUR_TOKEN, 2)]),
        ];
}
