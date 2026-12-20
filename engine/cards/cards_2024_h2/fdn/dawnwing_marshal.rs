// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnwing Marshal {1}{W}
//! Creature — Cat Soldier, 2/2
//!
//! Flying
//! {4}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 66e017a86cf9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnwingMarshal
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
