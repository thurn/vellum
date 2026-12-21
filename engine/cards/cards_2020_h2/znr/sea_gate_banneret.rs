// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Gate Banneret {W}
//! Creature — Kor Warrior, 1/2
//!
//! {4}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft e5fd1d9a2b15: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaGateBanneret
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
