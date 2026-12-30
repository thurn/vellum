// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasure Nabber {2}{R}
//! Creature — Goblin Rogue, 3/2
//!
//! Whenever an opponent taps an artifact for mana, gain control of that artifact until the end of
//! your next turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::TreasureNabber
    .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
        vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
        Players::EachOpponent,
    ))
    .effect(&modify(
        that_card(),
        &[Modification::Control],
        Duration::EndOfYourNextTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Artifact))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An opponent's artifact is kept through your next turn")
            .interaction(&[Card::SolRing])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::TreasureNabber])
            .battlefield(P1, &[Card::SolRing])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                THEM.activates(Card::SolRing, 0),
                Resolve,
                ME.controls(Card::SolRing, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                ME.controls(Card::SolRing, 1),
                advance_to(4, TurnStep::Upkeep),
                THEM.controls(Card::SolRing, 1),
            ]),
        Scenario::new("Tapping your own artifact triggers nothing")
            .interaction(&[Card::SolRing])
            .battlefield(P0, &[Card::TreasureNabber, Card::SolRing])
            .actions(&[ME.activates(Card::SolRing, 0), stack(0)]),
    ];
}
