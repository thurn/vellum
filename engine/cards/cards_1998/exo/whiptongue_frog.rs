// Generated from the card store by `just card header`: notes go below the end marker.
//! Whiptongue Frog {2}{U}
//! Creature — Frog, 1/3
//!
//! {U}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 8457d430a567, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiptongueFrog
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
