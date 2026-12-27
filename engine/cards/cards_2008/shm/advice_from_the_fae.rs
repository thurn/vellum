// Generated from the card store by `just card header`: notes go below the end marker.
//! Advice from the Fae {2/U}{2/U}{2/U}
//! Sorcery
//!
//! ({2/U} can be paid with any two mana or with {U}. This card's mana value is 6.)
//! Look at the top five cards of your library. If you control more creatures than each other
//! player, put two of those cards into your hand. Otherwise, put one of them into your hand. Then
//! put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));

pub static CARD: CardDef = Printed::AdviceFromTheFae
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            CREATURES,
            Comparison::MoreThan,
            Amount::Most(Players::EachOther(&Players::You), &CREATURES),
        ),
        &dig(you(), 5, taken_into_hand(2), LibraryOrder::Any),
        &dig(you(), 5, taken_into_hand(1), LibraryOrder::Any),
    ))])
    .card();
