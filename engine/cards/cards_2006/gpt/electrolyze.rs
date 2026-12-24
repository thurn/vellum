// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrolyze {1}{U}{R}
//! Instant
//!
//! Electrolyze deals 2 damage divided as you choose among one or two targets.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 19f0aab63a25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Electrolyze
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(1, 2))
        .effect(&sequence(&[deal_divided(2), draw(you(), 1)]))])
    .card();
