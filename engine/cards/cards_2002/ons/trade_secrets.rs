// Generated from the card store by `just card header`: notes go below the end marker.
//! Trade Secrets {1}{U}{U}
//! Sorcery
//!
//! Target opponent draws two cards, then you draw up to four cards. That opponent may repeat this
//! process as many times as they choose.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TradeSecrets
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&may_repeat(
            target_player(),
            &sequence(&[draw(target_player(), 2), draw_up_to(you(), 4)]),
        ))])
    .card();
