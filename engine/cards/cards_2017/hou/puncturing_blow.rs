// Generated from the card store by `just card header`: notes go below the end marker.
//! Puncturing Blow {2}{R}{R}
//! Sorcery
//!
//! Puncturing Blow deals 5 damage to target creature. If that creature would die this turn, exile
//! it instead.
// End of the generated card header.
// Provisional (unread 90e1123cb295, rulings, ui): `just set debt` says what is left to settle.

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
