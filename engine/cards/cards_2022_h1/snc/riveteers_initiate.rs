// Generated from the card store by `just card header`: notes go below the end marker.
//! Riveteers Initiate {1}{R}
//! Creature — Lizard Citizen, 2/2
//!
//! {1}{B/G}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (unread 4ce582586b0c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiveteersInitiate
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B/G}{1}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
