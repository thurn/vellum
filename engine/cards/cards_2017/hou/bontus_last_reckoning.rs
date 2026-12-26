// Generated from the card store by `just card header`: notes go below the end marker.
//! Bontu's Last Reckoning {1}{B}{B}
//! Sorcery
//!
//! Destroy all creatures. Lands you control don't untap during your next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BontusLastReckoning
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::CREATURE))),
        Effect::Keyword(&KeywordEffect::NextTime(NextTime::KeepTapped(
            you(),
            Types::LAND,
        ))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Bontu's Last Reckoning also holds a land that was played after it resolved",
    )
    .interaction(&[Card::LlanowarElves])
    .battlefield(P0, &[Card::Swamp; 3])
    .hand(
        P0,
        &[Card::BontusLastReckoning, Card::Forest, Card::LlanowarElves],
    )
    .library(P0, &[Card::Swamp; 2])
    .library(P1, &[Card::Swamp; 2])
    .actions(&[
        ME.casts(Card::BontusLastReckoning),
        Resolve,
        ME.plays(Card::Forest),
        ME.casts(Card::LlanowarElves),
        Resolve,
        advance_to(3, TurnStep::Upkeep),
        ME.tapped(Card::Forest, 1),
        ME.tapped(Card::Swamp, 3),
    ])];
}
