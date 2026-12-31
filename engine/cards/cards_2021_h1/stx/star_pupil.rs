// Generated from the card store by `just card header`: notes go below the end marker.
//! Star Pupil {W}
//! Creature — Human Wizard, 0/0
//!
//! This creature enters with a +1/+1 counter on it.
//! When this creature dies, put its counters on target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarPupil
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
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
            Scenario::new("Star Pupil passes its counter on when Murder destroys it")
                .interaction(&[Card::Murder, Card::Scrubland, Card::SilvercoatLion])
                .seed(0)
                .at(1, P0, TurnStep::Untap)
                .battlefield(
                    P0,
                    &[
                        Card::Scrubland,
                        Card::Scrubland,
                        Card::Scrubland,
                        Card::Scrubland,
                        Card::SilvercoatLion,
                    ],
                )
                .hand(P0, &[Card::StarPupil, Card::Murder])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::StarPupil),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, Card::Murder),
                    Action::choose(P0, DecisionKind::Target, Card::StarPupil),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::SilvercoatLion,
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                ]),
        ];
}
