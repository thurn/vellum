// Generated from the card store by `just card header`: notes go below the end marker.
//! Titan's Revenge {X}{R}{R}
//! Sorcery
//!
//! Titan's Revenge deals X damage to any target. Clash with an opponent. If you win, return Titan's
//! Revenge to its owner's hand. (Each clashing player reveals the top card of their library, then
//! puts that card on their choice of the top or bottom. A player wins if their card had a greater
//! mana value.)
// End of the generated card header.
// Provisional (unread fbb7858cc9e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TitansRevenge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            clash_with_an_opponent(),
            if_then(if_you_win_the_clash(), &return_to_hand(this())),
        ]))])
    .card();
