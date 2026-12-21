// Generated from the card store by `just card header`: notes go below the end marker.
//! Warren Elder {1}{W}
//! Creature — Rabbit Cleric, 2/2
//!
//! {3}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft dca9146677c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarrenElder
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
