// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Crab {4}{U}
//! Creature — Crab, 3/3
//!
//! {U}: This creature gains shroud until end of turn. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Provisional (unread 744f928b0c3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantCrab
    .abilities(
        &[Ability::activated(Cost::mana(mana("{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHROUD)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
