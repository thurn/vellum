// Generated from the card store by `just card header`: notes go below the end marker.
//! Shatterwing Pegasus {2}{W}
//! Creature — Pegasus, 2/3
//!
//! Flying
//! {4}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread c8429e67a894, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatterwingPegasus
    .keywords(Keywords::FLYING)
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
