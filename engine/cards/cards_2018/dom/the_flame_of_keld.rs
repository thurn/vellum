// Generated from the card store by `just card header`: notes go below the end marker.
//! The Flame of Keld {1}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Discard your hand.
//! II — Draw two cards.
//! III — If a red source you control would deal damage to a permanent or player this turn, it deals
//! that much damage plus 2 to that permanent or player instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A red source you control", to any permanent or player, you and yours among them.
static FROM_RED: DamageMatch = DamageMatch {
    source: Filter::All(&[Filter::Whose(&Players::You), Filter::Colors(Colors::RED)]),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::TheFlameOfKeld
    .abilities(&[
        Ability::chapter(1).effect(&Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        }),
        Ability::chapter(2).effect(&draw(you(), 2)),
        Ability::chapter(3).effect(&Effect::ReplaceDamage {
            matching: &FROM_RED,
            rewrite: Rewrite::Plus(2),
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();
