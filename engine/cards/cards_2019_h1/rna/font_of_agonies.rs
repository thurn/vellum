// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Agonies {B}
//! Enchantment
//!
//! Whenever you pay life, put that many blood counters on this enchantment.
//! {1}{B}, Remove four blood counters from this enchantment: Destroy target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfAgonies
    .abilities(&[
        Ability::triggered(&Trigger::pays_life(Players::You)).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::Blood,
            count: Amount::Carried,
        }),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::remove_n(CounterKind::Blood, 4)],
        ))
        .target(&TargetSpec::creature())
        .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Font of Agonies gets blood counters for life paid to Book of Rass")
                .interaction(&[Card::BookOfRass])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::FontOfAgonies,
                        Card::BookOfRass,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::activate(P0, Card::BookOfRass, 0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 18,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: Card::FontOfAgonies,
                        kind: CounterKind::Blood,
                        count: 2,
                    }),
                ]),
        ];
}
