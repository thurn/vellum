// Generated from the card store by `just card header`: notes go below the end marker.
//! For the Emperor! {3}{W}
//! Sorcery
//!
//! Creatures you control get +2/+2 and gain vigilance and lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 6b43d25a4f80, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForTheEmperor
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::LIFELINK)),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
