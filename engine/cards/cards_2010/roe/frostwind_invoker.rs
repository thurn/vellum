// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostwind Invoker {4}{U}
//! Creature — Merfolk Wizard, 3/3
//!
//! Flying
//! {8}: Creatures you control gain flying until end of turn.
// End of the generated card header.
// Phase draft 39e00b3cb4c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostwindInvoker
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{8}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
