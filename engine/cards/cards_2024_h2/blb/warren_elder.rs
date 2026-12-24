// Generated from the card store by `just card header`: notes go below the end marker.
//! Warren Elder {1}{W}
//! Creature — Rabbit Cleric, 2/2
//!
//! {3}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread dca9146677c1, rulings, ui): `just set debt` says what is left to settle.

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
