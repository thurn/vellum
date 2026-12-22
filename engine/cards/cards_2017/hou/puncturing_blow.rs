// Generated from the card store by `just card header`: notes go below the end marker.
//! Puncturing Blow {2}{R}{R}
//! Sorcery
//!
//! Puncturing Blow deals 5 damage to target creature. If that creature would die this turn, exile
//! it instead.
// End of the generated card header.
// Phase draft 90e1123cb295: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PuncturingBlow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
