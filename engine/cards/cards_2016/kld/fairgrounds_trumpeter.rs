// Generated from the card store by `just card header`: notes go below the end marker.
//! Fairgrounds Trumpeter {2}{G}
//! Creature — Elephant, 2/2
//!
//! At the beginning of each end step, if a +1/+1 counter was put on a permanent under your control
//! this turn, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FairgroundsTrumpeter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::CountersPutOnYourPermanents(Some(CounterKind::PlusOne)),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRUMPETER: &str = Card::FairgroundsTrumpeter;
    const GROWTH: &str = Card::Battlegrowth;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Fairgrounds Trumpeter grows at an opponent's end step after your counter")
            .interaction(&[GROWTH])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[TRUMPETER, Prop::Vanilla])
            .battlefield(P1, &[Card::Forest])
            .hand(P1, &[GROWTH])
            .actions(&[
                THEM.casts(GROWTH),
                THEM.targets(Prop::Vanilla),
                Resolve,
                advance_to(2, TurnStep::End),
                Resolve,
                ME.counters(TRUMPETER, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("Fairgrounds Trumpeter does not trigger without a counter this turn")
            .permanents(P0, &[Permanent::new(TRUMPETER).tapped()])
            .actions(&[
                advance_to(1, TurnStep::End),
                stack(0),
                ME.counters(TRUMPETER, CounterKind::PlusOne, 0),
            ]),
    ];
}
