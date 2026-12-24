// Generated from the card store by `just card header`: notes go below the end marker.
//! Bonds of Mortality {1}{G}
//! Enchantment
//!
//! When this enchantment enters, draw a card.
//! {G}: Creatures your opponents control lose hexproof and indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 6319689f7aea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BondsOfMortality
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::LoseKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
