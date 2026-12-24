// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerie Mystics {4}{W}
//! Creature — Bird Wizard, 3/3
//!
//! Flying
//! {1}{G}{U}: Creatures you control gain shroud until end of turn. (They can't be the targets of
//! spells or abilities.)
// End of the generated card header.
// Provisional (unread 9fd352cbc225, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerieMystics
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}{U}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
