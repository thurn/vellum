// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostwind Invoker {4}{U}
//! Creature — Merfolk Wizard, 3/3
//!
//! Flying
//! {8}: Creatures you control gain flying until end of turn.
// End of the generated card header.
// Provisional (unread 39e00b3cb4c8, rulings, ui): `just set debt` says what is left to settle.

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
