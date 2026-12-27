// Generated from the card store by `just card header`: notes go below the end marker.
//! Dunerider Outlaw {B}{B}
//! Creature — Human Rebel Rogue, 1/1
//!
//! Protection from green
//! At the beginning of each end step, if this creature dealt damage to an opponent this turn, put a
//! +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuneriderOutlaw
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::GREEN,
            ))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::DamageDealtByThisToPlayerThisTurn(Players::EachOpponent),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Damage to one of two opponents is damage to "an opponent".
        Scenario::new("one-of-two-opponents")
            .titled("damaging one of two opponents earns a counter")
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[Prop::Flier])
            .command_zone(P1, &[Prop::Flier])
            .command_zone(P2, &[Prop::Flier])
            .battlefield(P0, &[Card::DuneriderOutlaw])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Plains, Card::Plains])
            .library(P2, &[Card::Plains, Card::Plains])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::DuneriderOutlaw),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                advance_to(2, TurnStep::Upkeep),
                Player(P1).life(40),
                Player(P2).life(39),
                ME.counters(Card::DuneriderOutlaw, CounterKind::PlusOne, 1),
            ]),
    ];
}
