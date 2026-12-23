// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokka, Bold Boomeranger {U}{R}
//! Legendary Creature — Human Warrior Ally, 1/1
//!
//! When Sokka enters, discard up to two cards, then draw that many cards.
//! Whenever you cast an artifact or Lesson spell, put a +1/+1 counter on Sokka.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SokkaBoldBoomeranger
    .abilities(&[
        when_enters(&sequence(&[
            discard_up_to(you(), 2),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Subtype(Subtype::Lesson),
            ]),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
