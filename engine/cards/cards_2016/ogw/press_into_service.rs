// Generated from the card store by `just card header`: notes go below the end marker.
//! Press into Service {4}{R}
//! Sorcery
//!
//! Support 2. (Put a +1/+1 counter on each of up to two target creatures.)
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PressIntoService
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            TargetSpec::creature(),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(nth_target(1), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(nth_target(1)),
            modify(
                nth_target(1),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop, Join::Stop])
        .refers(&[
            (2, Reference::That(ReferenceNoun::Creature)),
            (3, Reference::It),
        ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // One creature is a target of both the support and the control change. It attacks
        // at once, and goes back with its counter at end of turn.
        Scenario::new("Press into Service supports the creature it takes")
            .hand(P0, &[Card::PressIntoService])
            .battlefield(P0, &[Card::Mountain; 5])
            .battlefield(P1, &[Card::GrizzlyBears])
            .library(P0, &[Card::Mountain; 4])
            .library(P1, &[Card::Mountain; 4])
            .actions(&[
                ME.casts(Card::PressIntoService),
                // Each target group has only the Bears to choose.
                ME.target_count(1),
                Resolve,
                ME.controls(Card::GrizzlyBears, 1),
                ME.counters(Card::GrizzlyBears, CounterKind::PlusOne, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::GrizzlyBears),
                advance_to(2, TurnStep::Upkeep),
                THEM.controls(Card::GrizzlyBears, 1),
                THEM.counters(Card::GrizzlyBears, CounterKind::PlusOne, 1),
                THEM.life(17),
            ]),
    ];
}
