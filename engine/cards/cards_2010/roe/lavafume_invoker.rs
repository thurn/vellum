// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavafume Invoker {2}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! {8}: Creatures you control get +3/+0 until end of turn.
// End of the generated card header.
// Provisional (unread c6c8bc71ff39, rulings, ui): `just set debt` says what is left to settle.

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
