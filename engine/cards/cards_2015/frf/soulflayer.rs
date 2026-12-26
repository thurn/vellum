// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulflayer {4}{B}{B}
//! Creature — Demon, 4/4
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! If a creature card with flying was exiled with this creature's delve ability, this creature has
//! flying. The same is true for first strike, double strike, deathtouch, haste, hexproof,
//! indestructible, lifelink, reach, trample, and vigilance.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The keywords it names. One of them, hexproof, takes each "hexproof from [quality]" of a card
/// as that same ability, as its ruling says.
const NAMED: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::HASTE)
    .union(Keywords::HEXPROOF_FAMILY)
    .union(Keywords::INDESTRUCTIBLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::REACH)
    .union(Keywords::TRAMPLE)
    .union(Keywords::VIGILANCE);

pub static CARD: CardDef = Printed::Soulflayer
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        modifications: &[Modification::BorrowKeywords {
            keywords: NAMED,
            from: &LentFrom::DelvePayment,
        }],
        condition: None,
    })])
    .card();
