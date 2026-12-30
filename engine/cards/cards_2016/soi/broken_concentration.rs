// Generated from the card store by `just card header`: notes go below the end marker.
//! Broken Concentration {1}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Madness {3}{U} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrokenConcentration
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{3}{U}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONCENTRATION: &str = Card::BrokenConcentration;
    const THRILL: &str = Card::ThrillOfPossibility;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Broken Concentration cast for madness counters the spell it was discarded to cast",
    )
    .interaction(&[THRILL])
    .hand(P0, &[THRILL, CONCENTRATION])
    // The one Mountain must pay Thrill's red mana, so there is only one way to pay each cost.
    .battlefield(
        P0,
        &[
            Card::Mountain,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .library(P0, &[Card::Forest, Card::Island])
    .actions(&[
        ME.casts(THRILL),
        ME.yes(),
        stack(2),
        Resolve,
        ME.has(Zone::Graveyard, CONCENTRATION, 1),
        ME.has(Zone::Graveyard, THRILL, 1),
        ME.has_cards(Zone::Hand, 0),
        ME.tapped(Card::Mountain, 1),
        ME.tapped(Card::Island, 5),
    ])];
}
