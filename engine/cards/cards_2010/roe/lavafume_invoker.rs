// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavafume Invoker {2}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! {8}: Creatures you control get +3/+0 until end of turn.
// End of the generated card header.
// Phase draft c6c8bc71ff39: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LavafumeInvoker
    .abilities(
        &[Ability::activated(Cost::mana(mana("{8}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(3, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
