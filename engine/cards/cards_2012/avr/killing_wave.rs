// Generated from the card store by `just card header`: notes go below the end marker.
//! Killing Wave {X}{B}
//! Sorcery
//!
//! For each creature, its controller sacrifices it unless they pay X life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KillingWave
    .abilities(&[Ability::spell().effect(&Effect::ForEachObject {
        objects: permanents(creature()),
        effect: &unless(
            &sacrifice(Objects::Each),
            Players::ControllerOf(Objects::Each),
            Cost::of_parts(&[CostPart::LifeFor(&Amount::X)]),
        ),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAVE: &str = Card::KillingWave;

    pub const SCENARIOS: &[Scenario] = &[
        // With 3 life a player pays 2 for one creature, and isn't offered it for the other.
        Scenario::new("Killing Wave offers no more life than a player has")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[WAVE])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Card::GrizzlyBears, Card::GrizzlyBears])
            .life(P1, 3)
            .library(P0, &[Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.casts(WAVE),
                ME.x(2),
                Resolve,
                THEM.yes(),
                THEM.life(1),
                THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                THEM.controls(Card::GrizzlyBears, 1),
            ]),
    ];
}
