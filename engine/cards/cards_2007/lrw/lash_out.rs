// Generated from the card store by `just card header`: notes go below the end marker.
//! Lash Out {1}{R}
//! Instant
//!
//! Lash Out deals 3 damage to target creature. Clash with an opponent. If you win, Lash Out deals 3
//! damage to that creature's controller. (Each clashing player reveals the top card of their
//! library, then puts that card on their choice of the top or bottom. A player wins if their card
//! had a greater mana value.)
// End of the generated card header.
// Provisional (unread 4f687343d96f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LashOut
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            clash_with_an_opponent(),
            if_then(
                if_you_win_the_clash(),
                &deal_damage_to(controller_of(target()), 3),
            ),
        ]))])
    .card();
