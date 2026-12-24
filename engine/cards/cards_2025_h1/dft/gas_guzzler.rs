// Generated from the card store by `just card header`: notes go below the end marker.
//! Gas Guzzler {B}
//! Creature — Vampire Rogue, 2/1
//!
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! This creature enters tapped.
//! Max speed — {B}, Sacrifice another creature or Vehicle: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GasGuzzler
    .abilities(&[
        Ability::start_your_engines(),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::max_speed(
            Ability::activated(Cost::of(
                mana("{B}"),
                &[CostPart::sacrifice_another(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Vehicle),
                ]))],
            ))
            .effect(&draw(you(), 1)),
        ),
    ])
    .card();
