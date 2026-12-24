// Generated from the card store by `just card header`: notes go below the end marker.
//! Watercourser {2}{U}
//! Creature — Elemental, 2/3
//!
//! {U}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 884103abb80f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Watercourser
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
