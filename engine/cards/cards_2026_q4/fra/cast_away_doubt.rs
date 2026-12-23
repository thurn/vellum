// Generated from the card store by `just card header`: notes go below the end marker.
//! Cast Away Doubt {2}{B}
//! Sorcery
//!
//! Draw two cards. Cast Away Doubt deals 2 damage to each player.
// End of the generated card header.
// Phase draft eda9a1f3e869: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
