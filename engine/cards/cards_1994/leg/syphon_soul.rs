// Generated from the card store by `just card header`: notes go below the end marker.
//! Syphon Soul {2}{B}
//! Sorcery
//!
//! Syphon Soul deals 2 damage to each other player. You gain life equal to the damage dealt this
//! way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyphonSoul
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(Players::EachOther(&Players::You)),
            amount: Amount::Fixed(2),
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::ThatMany,
        },
    ]))])
    .card();
