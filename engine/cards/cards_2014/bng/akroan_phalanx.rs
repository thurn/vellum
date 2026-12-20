// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroan Phalanx {3}{W}
//! Creature — Human Soldier, 3/3
//!
//! Vigilance
//! {2}{R}: Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Phase draft c2c948eec632: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkroanPhalanx
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
