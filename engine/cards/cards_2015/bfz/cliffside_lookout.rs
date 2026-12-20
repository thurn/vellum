// Generated from the card store by `just card header`: notes go below the end marker.
//! Cliffside Lookout {W}
//! Creature — Kor Scout Ally, 1/1
//!
//! {4}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 429bfb0d1fbd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CliffsideLookout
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
