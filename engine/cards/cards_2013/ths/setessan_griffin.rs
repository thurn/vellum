// Generated from the card store by `just card header`: notes go below the end marker.
//! Setessan Griffin {4}{W}
//! Creature — Griffin, 3/2
//!
//! Flying
//! {2}{G}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 4d6a853deb80, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SetessanGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
