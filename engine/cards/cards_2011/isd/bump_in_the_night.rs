// Generated from the card store by `just card header`: notes go below the end marker.
//! Bump in the Night {B}
//! Sorcery
//!
//! Target opponent loses 3 life.
//! Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 9876619a0455, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BumpInTheNight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&lose_life(target_player(), 3))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Life lost to Bump in the Night and damage from Lava Axe can reduce a player to 0",
    )
    .interaction(&[Card::LavaAxe, Card::ElderscaleWurm])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
        ],
    )
    .hand(P0, &[Card::LavaAxe, Card::BumpInTheNight])
    .library(P0, &[Card::Island; 20])
    .life(P1, 8)
    .battlefield(P1, &[Card::ElderscaleWurm])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::BumpInTheNight),
        Action::cast(P0, Card::LavaAxe),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 0,
        }),
    ])];
}
