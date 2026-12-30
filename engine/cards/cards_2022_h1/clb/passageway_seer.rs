// Generated from the card store by `just card header`: notes go below the end marker.
//! Passageway Seer {3}{B}
//! Creature — Tiefling Warlock, 2/2
//!
//! Lifelink
//! When this creature enters, you take the initiative.
//! At the beginning of your end step, if you have the initiative, put a +1/+1 counter on this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PlayerDesignation;

pub static CARD: CardDef = Printed::PassagewaySeer
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Holds(
                Players::You,
                PlayerDesignation::Initiative,
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEER: &str = Card::PassagewaySeer;

    /// The end step puts a counter on the Seer while its controller has the initiative, and not
    /// after the opponent's creature has taken it by dealing combat damage.
    const ONLY_WHILE_HELD: Scenario =
        Scenario::new("Passageway Seer grows only while its controller has the initiative")
            .hand(P0, &[SEER])
            .battlefield(P0, &[Card::Swamp; 4])
            .library(P0, &[Card::Forest, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P1, &[Card::Island, Card::Forest, Card::Island])
            .actions(&[
                ME.casts(SEER),
                Resolve,
                Resolve,
                Resolve,
                Resolve,
                ME.picks_up_to(Card::Forest),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.counters(SEER, CounterKind::PlusOne, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                Resolve,
                Resolve,
                THEM.picks_up_to(Card::Forest),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::End),
                stack(0),
                ME.counters(SEER, CounterKind::PlusOne, 1),
            ]);

    pub const SCENARIOS: &[Scenario] = &[ONLY_WHILE_HELD];
}
