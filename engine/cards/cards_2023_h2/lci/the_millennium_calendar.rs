// Generated from the card store by `just card header`: notes go below the end marker.
//! The Millennium Calendar {1}
//! Legendary Artifact
//!
//! Whenever you untap one or more permanents during your untap step, put that many time counters on
//! The Millennium Calendar.
//! {2}, {T}: Double the number of time counters on The Millennium Calendar.
//! When there are 1,000 or more time counters on The Millennium Calendar, sacrifice it and each
//! opponent loses 1,000 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// 1,000, which is more than one `Amount::Fixed` holds.
const THOUSAND: Amount = Amount::Times(10, &Amount::Fixed(100));

pub static CARD: CardDef = Printed::TheMillenniumCalendar
    .abilities(&[
        Ability::triggered(&Trigger::you_untap_in_untap_step(Filter::Any)).effect(
            &Effect::AddCounters {
                objects: Objects::This,
                kind: CounterKind::Time,
                count: Amount::Carried,
            },
        ),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .effect(&double_counters(this(), CounterKind::Time)),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Time),
            Comparison::AtLeast,
            THOUSAND,
        )))
        .effect(&sequence(&[
            sacrifice(this()),
            Effect::LoseLife {
                player: Players::EachOpponent,
                amount: THOUSAND,
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Millennium Calendar ignores a permanent untapped by an ability")
                .interaction(&[Card::AphettoAlchemist])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::TheMillenniumCalendar, Card::AphettoAlchemist])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::activate(P0, Card::AphettoAlchemist, 0),
                    Action::choose(P0, DecisionKind::Target, Card::AphettoAlchemist),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::TheMillenniumCalendar,
                        kind: CounterKind::Time,
                        count: 0,
                    }),
                ]),
        ];
}
