// Generated from the card store by `just card header`: notes go below the end marker.
//! Pollywog Prodigy {1}{U}
//! Creature — Frog Wizard, 1/3
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! Whenever an opponent casts a noncreature spell with mana value less than this creature's power,
//! draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PollywogProdigy
    .abilities(&[
        Ability::evolve(),
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::All(&[
                noncreature(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::LessThan,
                    StatValue::Amount(&Amount::Power(Objects::This)),
                ),
            ]),
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
