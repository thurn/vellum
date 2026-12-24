// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghor-Clan Bloodscale {3}{R}
//! Creature — Lizard Warrior, 2/1
//!
//! First strike
//! {3}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 8b243ebfa3b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhorClanBloodscale
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .once_each_turn()
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
