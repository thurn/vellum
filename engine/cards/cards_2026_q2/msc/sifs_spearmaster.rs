// Generated from the card store by `just card header`: notes go below the end marker.
//! Sif's Spearmaster {2}{R}
//! Creature — God Warrior Hero, 1/4
//!
//! {T}: This creature deals damage equal to its power to target opponent.
// End of the generated card header.
// Provisional (unread 056b8fe59123, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SifsSpearmaster
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::opponent())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Power(Objects::This),
        })])
    .card();
