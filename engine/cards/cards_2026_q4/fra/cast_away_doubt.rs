// Generated from the card store by `just card header`: notes go below the end marker.
//! Cast Away Doubt {2}{B}
//! Sorcery
//!
//! Draw two cards. Cast Away Doubt deals 2 damage to each player.
// End of the generated card header.
// Provisional (unread eda9a1f3e869, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastAwayDoubt
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        Effect::DealDamage {
            to: Recipients::Players(each_player()),
            amount: Amount::Fixed(2),
        },
    ]))])
    .card();
