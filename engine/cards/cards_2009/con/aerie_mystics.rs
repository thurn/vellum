// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerie Mystics {4}{W}
//! Creature — Bird Wizard, 3/3
//!
//! Flying
//! {1}{G}{U}: Creatures you control gain shroud until end of turn. (They can't be the targets of
//! spells or abilities.)
// End of the generated card header.
// Phase draft 9fd352cbc225: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
