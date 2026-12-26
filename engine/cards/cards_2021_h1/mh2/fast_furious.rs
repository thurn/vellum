// Generated from the card store by `just card header`: notes go below the end marker.
//! Fast {2}{R}
//! Instant
//!
//! Discard a card, then draw two cards.
//!
//! Furious {3}{R}{R}
//! Sorcery
//!
//! Furious deals 3 damage to each creature without flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FastFurious,
    PrintedShape::Fast,
    &[
        Printed::Fast.abilities(&[Ability::spell()
            .effect(&sequence(&[discard(you(), 1), draw(you(), 2)]))]),
        Printed::Furious.abilities(&[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]))),
            amount: Amount::Fixed(3),
        })]),
    ],
);
