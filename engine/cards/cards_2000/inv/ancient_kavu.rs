// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Kavu {3}{R}
//! Creature — Kavu, 3/3
//!
//! {2}: This creature becomes colorless until end of turn.
// End of the generated card header.
// Provisional (unread 12b223fe3d0b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientKavu
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::SetColors(Colors::NONE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
