// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambush Paratrooper {1}{W}
//! Creature — Human Soldier, 1/2
//!
//! Flash
//! Flying
//! {5}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 2f1c6c5e9343: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbushParatrooper
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(
        &[Ability::activated(Cost::mana(mana("{5}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
