// Generated from the card store by `just card header`: notes go below the end marker.
//! Bad Deal {4}{B}{B}
//! Sorcery
//!
//! You draw two cards and each opponent discards two cards. Each player loses 2 life.
// End of the generated card header.
// Provisional (unread 451acbc80384, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BadDeal
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        discard(each_opponent(), 2),
        lose_life(each_player(), 2),
    ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And, Join::Stop])])
    .card();
