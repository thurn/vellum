// Generated from the card store by `just card header`: notes go below the end marker.
//! Sabertooth Mauler {3}{G}
//! Creature — Cat, 3/3
//!
//! At the beginning of your end step, if a creature died this turn, put a +1/+1 counter on this
//! creature and untap it.
// End of the generated card header.
// Provisional (unread 0ccebd7aa217, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SabertoothMauler
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                Effect::Untap(this()),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
