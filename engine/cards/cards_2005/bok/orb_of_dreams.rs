// Generated from the card store by `just card header`: notes go below the end marker.
//! Orb of Dreams {3}
//! Artifact
//!
//! Permanents enter tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrbOfDreams
    .abilities(&[Ability::replacing(&Replacement::enter_tapped(&Filter::Any))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JOURNEYS: &str = Card::AzusasManyJourneys;

    pub const SCENARIOS: &[Scenario] = &[
        // The Orb and the Saga's own lore counter both apply as the Saga enters.
        Scenario::new("a Saga enters tapped under Orb of Dreams and its first chapter resolves")
            .interaction(&[JOURNEYS])
            .battlefield(P0, &[Card::OrbOfDreams, Card::Forest, Card::Forest])
            .hand(P0, &[JOURNEYS])
            .actions(&[ME.casts(JOURNEYS), Resolve, Resolve, ME.tapped(JOURNEYS, 1)]),
    ];
}
