// Generated from the card store by `just card header`: notes go below the end marker.
//! Conclave Mentor {G}{W}
//! Creature — Centaur Cleric, 2/2
//!
//! If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1
//! counters are put on that creature instead.
//! When this creature dies, you gain life equal to its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConclaveMentor
    .abilities(&[
        Ability::replacing(&Replacement::counters_put(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        )),
        Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::This),
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Conclave Mentor's death gains life equal to its grown power")
            .interaction(&[Card::GiantGrowth, Card::Terror])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::ConclaveMentor, Card::Forest, Card::Swamp, Card::Swamp],
            )
            .hand(P0, &[Card::Terror, Card::GiantGrowth])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::GiantGrowth),
                Action::pass(P0),
                Action::cast(P0, Card::Terror),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 25,
                }),
            ]),
        Scenario::new("Conclave Mentor adds a counter to Bond Beetle's counter")
            .interaction(&[Card::BondBeetle])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::ConclaveMentor, Card::Forest])
            .hand(P0, &[Card::BondBeetle])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::BondBeetle),
                Action::choose(P0, DecisionKind::Target, Card::ConclaveMentor),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::ConclaveMentor,
                    kind: CounterKind::PlusOne,
                    count: 2,
                }),
            ]),
    ];
}
