// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Nightmare {1}{B}{B}
//! Creature — Nightmare, 4/5
//!
//! Menace
//! When this creature enters, target opponent puts a deathtouch counter on a creature they control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HuntedNightmare
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                Players::Target(SpecIx::new(0)),
                cards_in(
                    Zone::Battlefield,
                    &Players::Target(SpecIx::new(0)),
                    creature(),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            player_adds_counters(
                Players::Target(SpecIx::new(0)),
                those(),
                CounterKind::Deathtouch,
                1,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NIGHTMARE: &str = Card::HuntedNightmare;
    const VORINCLEX: &str = Card::VorinclexMonstrousRaider;
    const BEAR: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Your Vorinclex halves the deathtouch counter the opponent puts")
            .interaction(&[VORINCLEX])
            .battlefield(P0, &[VORINCLEX, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[NIGHTMARE])
            .battlefield(P1, &[BEAR])
            .library(P0, &[Card::Swamp; 3])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.casts(NIGHTMARE),
                Resolve,
                Resolve,
                THEM.counters(BEAR, CounterKind::Deathtouch, 0),
            ]),
        Scenario::new("Opponent's Vorinclex doubles the deathtouch counter they put")
            .interaction(&[VORINCLEX])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[NIGHTMARE])
            .battlefield(P1, &[VORINCLEX, BEAR])
            .library(P0, &[Card::Swamp; 3])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.casts(NIGHTMARE),
                Resolve,
                Resolve,
                THEM.chooses(DecisionKind::ChooseObject, BEAR),
                THEM.counters(BEAR, CounterKind::Deathtouch, 2),
            ]),
    ];
}
