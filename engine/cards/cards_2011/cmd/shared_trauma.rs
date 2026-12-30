// Generated from the card store by `just card header`: notes go below the end marker.
//! Shared Trauma {B}
//! Sorcery
//!
//! Join forces — Starting with you, each player may pay any amount of mana. Each player mills X
//! cards, where X is the total amount of mana paid this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SharedTrauma
    .abilities(&[Ability::spell().effect(&Effect::join_mana(&Effect::Mill {
        player: each_player(),
        count: Amount::ThatMany,
    }))])
    .card();
