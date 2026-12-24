// Generated from the card store by `just card header`: notes go below the end marker.
//! Stream Hopper {U/R}
//! Creature — Goblin, 1/1
//!
//! {U/R}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 17e222ff53d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StreamHopper
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U/R}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
