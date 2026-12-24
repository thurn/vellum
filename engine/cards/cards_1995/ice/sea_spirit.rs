// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea Spirit {4}{U}
//! Creature — Elemental Spirit, 2/3
//!
//! {U}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread df5e6d19c673, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaSpirit
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
