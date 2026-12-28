// Generated from the card store by `just card header`: notes go below the end marker.
//! Protean Raider {1}{U}{R}
//! Creature — Shapeshifter Pirate, 2/2
//!
//! Raid — If you attacked this turn, you may have this creature enter as a copy of any creature on
//! the battlefield.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProteanRaider
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::Types(Types::CREATURE),
        None,
    ))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAIDER: &str = Card::ProteanRaider;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Protean Raider cast without an attack this turn enters as itself")
            .interaction(&[BEARS])
            .hand(P0, &[RAIDER])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Mountain, BEARS])
            .actions(&[
                ME.casts(RAIDER),
                Resolve,
                ME.has(Zone::Battlefield, RAIDER, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.has(Zone::Battlefield, RAIDER, 1),
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("Protean Raider cast after an attack enters as a copy of the attacker")
            .interaction(&[BEARS])
            .hand(P0, &[RAIDER])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Mountain, BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.casts(RAIDER),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.controls(BEARS, 2),
            ]),
    ];
}
