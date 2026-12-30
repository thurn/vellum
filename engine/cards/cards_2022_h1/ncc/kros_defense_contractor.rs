// Generated from the card store by `just card header`: notes go below the end marker.
//! Kros, Defense Contractor {1}{G}{W}{U}
//! Legendary Creature — Cat Advisor, 2/4
//!
//! At the beginning of your upkeep, put a shield counter on target creature an opponent controls.
//! Whenever you put one or more counters on a creature you don't control, tap that creature and
//! goad it. It gains trample until your next turn. (Until your next turn, that creature attacks
//! each combat if able and attacks a player other than you if able.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const A_CREATURE_YOU_DONT_CONTROL: Subject = Subject::A(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
]));

pub static CARD: CardDef = Printed::KrosDefenseContractor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::Shield, 1)),
        Ability::triggered(
            &const {
                Trigger::counters_put(None, A_CREATURE_YOU_DONT_CONTROL)
                    .batched()
                    .whose(Players::You)
            },
        )
        .effect(&sequence(&[
            Effect::Tap(that_card()),
            goad(that_card()),
            modify(
                that_card(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::UntilYourNextTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A shield counter on an opponent's creature taps and goads it")
                .battlefield(P0, &[Card::KrosDefenseContractor])
                .battlefield(P1, &[Card::GrizzlyBears])
                .library(P0, &[Card::Forest])
                .at(1, P1, TurnStep::End)
                .actions(&[
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.tapped(Card::GrizzlyBears, 1),
                ]),
        ];
}
