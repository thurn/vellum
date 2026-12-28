// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Widow, Intel Expert {2}{W}
//! Legendary Creature — Human Spy Hero, 3/3
//!
//! First strike
//! Whenever Black Widow deals combat damage to an opponent, you and that player each draw two
//! cards.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackWidowIntelExpert
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(
        &Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent),
    )
    .effect(&sequence(&[draw(you(), 2), draw(Players::ThatPlayer, 2)]))])
    .card();
