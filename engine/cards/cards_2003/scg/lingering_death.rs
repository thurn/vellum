// Generated from the card store by `just card header`: notes go below the end marker.
//! Lingering Death {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of the end step of enchanted creature's controller, that player sacrifices that
//! creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LingeringDeath
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step_of_the_host(TurnStep::End)).effect(&if_then(
            // "That player" sacrifices it, and only while they control it (CR 701.21a).
            Condition::WasControlledBy(Objects::TriggeredOn, &Players::ThatPlayer),
            &sacrifice(matching(&Objects::TriggeredOn, Filter::Any)),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Lingering Death sacrifices an opponent's creature at that opponent's end step",
    )
    .hand(P0, &[Card::LingeringDeath])
    .battlefield(P0, &[Card::Swamp, Card::Swamp])
    .battlefield(P1, &[Card::GrizzlyBears])
    .library(P0, &[Card::Swamp, Card::Swamp])
    .library(P1, &[Card::Swamp, Card::Swamp])
    .actions(&[
        ME.casts(Card::LingeringDeath),
        Resolve,
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.done_attacking(),
        advance_to(2, TurnStep::End),
        Resolve,
        ME.has(Zone::Graveyard, Card::LingeringDeath, 1),
        THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
    ])];
}
