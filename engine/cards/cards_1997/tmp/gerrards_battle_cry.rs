// Generated from the card store by `just card header`: notes go below the end marker.
//! Gerrard's Battle Cry {W}
//! Enchantment
//!
//! {2}{W}: Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread b7bd0df60885, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GerrardsBattleCry
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
