// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of Glaciers {2}{U}{U}
//! Creature — Elemental, 2/5
//!
//! {U}: This creature gets +1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread f10d56f0cd79, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScionOfGlaciers
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
