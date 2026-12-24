// Generated from the card store by `just card header`: notes go below the end marker.
//! Bot Bashing Time {3}{R}
//! Sorcery
//!
//! Bot Bashing Time deals 6 damage to target creature. If that creature would die this turn, exile
//! it instead.
// End of the generated card header.
// Phase draft bd0cde0afaee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BotBashingTime
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
