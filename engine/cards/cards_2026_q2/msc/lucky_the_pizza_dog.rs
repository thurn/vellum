// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucky the Pizza Dog {1}{G}
//! Legendary Creature — Dog, 2/2
//!
//! Whenever you cast a Cat, Dog, or Hero spell, create a Food token. (It's an artifact with "{2},
//! {T}, Sacrifice this token: You gain 3 life.")
//! At the beginning of each end step, if you gained life this turn, put a +1/+1 counter on Lucky.
// End of the generated card header.
// Provisional (unread 50c9ba63f139, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Cat),
            Filter::Subtype(Subtype::Dog),
            Filter::Subtype(Subtype::Hero),
        ])
    },
);

pub static CARD: CardDef = Printed::LuckyThePizzaDog
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&FOOD]);
