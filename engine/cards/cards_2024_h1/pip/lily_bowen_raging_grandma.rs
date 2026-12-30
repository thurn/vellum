// Generated from the card store by `just card header`: notes go below the end marker.
//! Lily Bowen, Raging Grandma {3}{G}
//! Legendary Creature — Mutant Warrior, 0/0
//!
//! Vigilance
//! Lily Bowen enters with two +1/+1 counters on it.
//! At the beginning of your upkeep, double the number of +1/+1 counters on Lily Bowen if its power
//! is 16 or less. Otherwise, remove all but one +1/+1 counter from it, then you gain 1 life for
//! each +1/+1 counter removed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilyBowenRagingGrandma
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&if_else(
            Condition::Compare(
                Amount::Power(Objects::This),
                Comparison::AtMost,
                Amount::Fixed(16),
            ),
            &double_counters(this(), CounterKind::PlusOne),
            &sequence(&[
                Effect::Keyword(&KeywordEffect::RemoveAllBut {
                    kind: CounterKind::PlusOne,
                    keep: 1,
                }),
                Effect::GainLife {
                    player: Players::You,
                    amount: Amount::ThatMany,
                },
            ]),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LILY: &str = Card::LilyBowenRagingGrandma;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::End)
            .life(P0, 10)
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("Lily Bowen at power 16 doubles her counters at your upkeep")
            .permanents(
                P0,
                &[Permanent::new(LILY).counters(CounterKind::PlusOne, 16)],
            )
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.counters(LILY, CounterKind::PlusOne, 32),
                ME.life(10),
            ]),
        setup("Lily Bowen at power 17 keeps one counter and gains life for each removed")
            .permanents(
                P0,
                &[Permanent::new(LILY).counters(CounterKind::PlusOne, 17)],
            )
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.counters(LILY, CounterKind::PlusOne, 1),
                ME.life(26),
            ]),
        setup("Lily Bowen does nothing on the other player's upkeep")
            .at(1, P0, TurnStep::End)
            .permanents(
                P0,
                &[Permanent::new(LILY).counters(CounterKind::PlusOne, 17)],
            )
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                stack(0),
                ME.counters(LILY, CounterKind::PlusOne, 17),
                ME.life(10),
            ]),
    ];
}
