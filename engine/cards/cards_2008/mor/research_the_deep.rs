// Generated from the card store by `just card header`: notes go below the end marker.
//! Research the Deep {1}{U}
//! Sorcery
//!
//! Draw a card. Clash with an opponent. If you win, return Research the Deep to its owner's hand.
//! (Each clashing player reveals the top card of their library, then puts that card on their choice
//! of the top or bottom. A player wins if their card had a greater mana value.)
// End of the generated card header.
// Provisional (unread cf15ecf7c244, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResearchTheDeep
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 1),
        clash_with_an_opponent(),
        if_then(if_you_win_the_clash(), &return_to_hand(this())),
    ]))])
    .card();
