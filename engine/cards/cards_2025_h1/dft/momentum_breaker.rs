// Generated from the card store by `just card header`: notes go below the end marker.
//! Momentum Breaker {1}{B}
//! Enchantment
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! When this enchantment enters, each opponent sacrifices a creature or Vehicle of their choice.
//! Each opponent who can't discards a card.
//! {2}, Sacrifice this enchantment: You gain life equal to your speed.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MomentumBreaker
    .abilities(&[
        Ability::start_your_engines(),
        when_enters(&sequence(&[
            sacrifice_chosen(
                each_opponent(),
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
                1,
            ),
            discard(Players::Unable, 1),
        ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(
            &Effect::GainLife {
                player: Players::You,
                amount: Amount::Speed(Players::You),
            },
        ),
    ])
    .card();
