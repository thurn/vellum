// Generated from the card store by `just card header`: notes go below the end marker.
//! Minds Aglow {U}
//! Sorcery
//!
//! Join forces — Starting with you, each player may pay any amount of mana. Each player draws X
//! cards, where X is the total amount of mana paid this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindsAglow
    .abilities(&[Ability::spell().effect(&Effect::join_mana(&Effect::Draw {
        player: each_player(),
        count: Amount::ThatMany,
    }))])
    .card();
