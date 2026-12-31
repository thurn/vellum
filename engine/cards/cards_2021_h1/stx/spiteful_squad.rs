// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Squad {2}{W}{B}
//! Creature — Human Warlock, 0/0
//!
//! Deathtouch
//! This creature enters with two +1/+1 counters on it.
//! When this creature dies, put its counters on target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpitefulSquad
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_counters_of(this(), target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Spiteful Squad passes its counters on when Murder destroys it")
                .interaction(&[Card::Murder, Card::Squire])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .permanents(
                    P0,
                    &[
                        Permanent::new(Card::SpitefulSquad).counters(CounterKind::PlusOne, 2),
                        Permanent::new(Card::Squire),
                        Permanent::new(Card::Swamp),
                        Permanent::new(Card::Swamp),
                        Permanent::new(Card::Swamp),
                    ],
                )
                .hand(P0, &[Card::Murder])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::Murder),
                    Action::choose(P0, DecisionKind::Target, Card::SpitefulSquad),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::Squire,
                        kind: CounterKind::PlusOne,
                        count: 2,
                    }),
                ]),
        ];
}
