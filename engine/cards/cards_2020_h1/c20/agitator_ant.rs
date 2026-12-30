// Generated from the card store by `just card header`: notes go below the end marker.
//! Agitator Ant {2}{R}
//! Creature — Insect, 2/2
//!
//! At the beginning of your end step, each player may put two +1/+1 counters on a creature they
//! control. Goad each creature that had counters put on it this way. (Until your next turn, those
//! creatures attack each combat if able and attack a player other than you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Each player chooses in turn order, then all the counters are put at once (see CR 101.4). A
/// creature that could not get the counters is not goaded.
pub static CARD: CardDef = Printed::AgitatorAnt
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            for_each_player(
                each_player(),
                &may_choose(
                    that_player(),
                    permanents_controlled_by(&Players::ThatPlayer, creature()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
            ),
            add_counters(those(), CounterKind::PlusOne, 2),
            goad(Objects::Matching(&Objects::GotCounters, creature())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANT: &str = Card::AgitatorAnt;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature got a +1/+1 counter from this player earlier in the turn, but none
        // this way.
        Scenario::new("a chosen creature that can't get the counters is not goaded")
            .interaction(&[Card::Solemnity, Card::Battlegrowth])
            .battlefield(
                P0,
                &[ANT, Card::Forest, Card::Plains, Card::Plains, Card::Plains],
            )
            .hand(P0, &[Card::Battlegrowth, Card::Solemnity])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Card::Battlegrowth),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.casts(Card::Solemnity),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.no(),
                // Their one creature is chosen for them.
                THEM.yes(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.deciding(DecisionKind::Attacker, 2),
            ]),
    ];
}
