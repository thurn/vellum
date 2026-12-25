// Generated from the card store by `just card header`: notes go below the end marker.
//! Fang Dragon {5}{R}{R}
//! Creature — Dragon, 6/3
//!
//! Flying
//!
//! Forktail Sweep {1}{R}
//! Sorcery — Adventure
//!
//! Forktail Sweep deals 1 damage to each creature you don't control. (Then exile this card. You may
//! cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 1db15bbf0a3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FangDragon,
    PrintedShape::FangDragon,
    &[
        Printed::FangDragon.keywords(Keywords::FLYING),
        Printed::ForktailSweep.abilities(&[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
            ]))),
            amount: Amount::Fixed(1),
        })]),
    ],
);
