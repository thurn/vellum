// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulling Teeth {1}{B}
//! Sorcery
//!
//! Clash with an opponent. If you win, target player discards two cards. Otherwise, that player
//! discards a card. (Each clashing player reveals the top card of their library, then puts that
//! card on their choice of the top or bottom. A player wins if their card had a greater mana
//! value.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PullingTeeth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            clash_with_an_opponent(),
            if_else(
                if_you_win_the_clash(),
                &discard(target_player(), 2),
                &discard(target_player(), 1),
            ),
        ]))])
    .card();
