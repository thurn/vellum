// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephyrim {3}{W}
//! Creature — Human Warrior, 3/3
//!
//! Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! Flying, vigilance
//! Miracle {1}{W} (You may cast this card for its miracle cost when you draw it if it's the first
//! card you drew this turn.)
// End of the generated card header.
// Provisional (unread 1bc689034b0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Zephyrim
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::miracle(), Ability::SQUAD])
    .casting(&[
        CastingOption::squad(mana("{2}")),
        CastingOption::Miracle(mana("{1}{W}")),
    ])
    .card();
