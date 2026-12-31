// Generated from the card store by `just card header`: notes go below the end marker.
//! Acrobatic Cheerleader {1}{W}
//! Creature — Human Survivor, 2/2
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, put a flying
//! counter on it. This ability triggers only once.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcrobaticCheerleader
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .triggers_only_once()
            .effect(&add_counters(this(), CounterKind::Flying, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a blinked Acrobatic Cheerleader can get a flying counter again")
                .interaction(&[Card::MomentaryBlink])
                .battlefield(
                    P0,
                    &[Card::AcrobaticCheerleader, Card::Plains, Card::Plains],
                )
                .hand(P0, &[Card::MomentaryBlink])
                .library(P0, &[Card::Island; 6])
                .library(P1, &[Card::Island; 6])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::AcrobaticCheerleader),
                    advance_to(1, TurnStep::PostcombatMain),
                    Resolve,
                    ME.counters(Card::AcrobaticCheerleader, CounterKind::Flying, 1),
                    ME.casts(Card::MomentaryBlink),
                    ME.counters(Card::AcrobaticCheerleader, CounterKind::Flying, 0),
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Card::AcrobaticCheerleader),
                    advance_to(3, TurnStep::PostcombatMain),
                    Resolve,
                    ME.counters(Card::AcrobaticCheerleader, CounterKind::Flying, 1),
                ]),
        ];
}
