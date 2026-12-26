// Generated from the card store by `just card header`: notes go below the end marker.
//! Keruga, the Macrosage {3}{G/U}{G/U}
//! Legendary Creature — Dinosaur Hippo, 5/4
//!
//! Companion — Your starting deck contains only cards with mana value 3 or greater and land cards.
//! (If this card is your chosen companion, you may put it into your hand from outside the game for
//! {3} as a sorcery.)
//! When Keruga enters, draw a card for each other permanent you control with mana value 3 or
//! greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KerugaTheMacrosage
    .abilities(&[
        Ability::companion(&DeckCondition {
            each: Filter::Any,
            has: Filter::AnyOf(&[mana_value_at_least(3), Filter::Types(Types::LAND)]),
        }),
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                mana_value_at_least(3),
            ])))),
        }),
    ])
    .card();
