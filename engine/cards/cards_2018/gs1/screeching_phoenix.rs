// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Phoenix {4}{R}{R}
//! Creature — Phoenix, 4/4
//!
//! Flying
//! {2}{R}: Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Phase draft 2135204f2ac0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingPhoenix
    .keywords(Keywords::FLYING)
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
