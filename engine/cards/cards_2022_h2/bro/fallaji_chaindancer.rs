// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallaji Chaindancer {3}{R}
//! Creature — Human Soldier, 2/4
//!
//! {2}: This creature gains double strike until end of turn.
// End of the generated card header.
// Provisional (unread 713091c50dfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallajiChaindancer
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
