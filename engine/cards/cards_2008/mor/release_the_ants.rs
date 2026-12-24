// Generated from the card store by `just card header`: notes go below the end marker.
//! Release the Ants {1}{R}
//! Instant
//!
//! Release the Ants deals 1 damage to any target. Clash with an opponent. If you win, return
//! Release the Ants to its owner's hand. (Each clashing player reveals the top card of their
//! library, then puts that card on their choice of the top or bottom. A player wins if their card
//! had a greater mana value.)
// End of the generated card header.
// Provisional (unread 011d765d7b29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReleaseTheAnts
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            clash_with_an_opponent(),
            if_then(if_you_win_the_clash(), &return_to_hand(this())),
        ]))])
    .card();
