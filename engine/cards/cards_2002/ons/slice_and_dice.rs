// Generated from the card store by `just card header`: notes go below the end marker.
//! Slice and Dice {4}{R}{R}
//! Sorcery
//!
//! Slice and Dice deals 4 damage to each creature.
//! Cycling {2}{R} ({2}{R}, Discard this card: Draw a card.)
//! When you cycle this card, you may have it deal 1 damage to each creature.
// End of the generated card header.
// Provisional (unread 92a5db86470a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SliceAndDice
    .abilities(&[
        Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(4),
        }),
        Ability::cycling(mana("{2}{R}")),
        Ability::when_cycled(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(1),
            },
        )),
    ])
    .card();
