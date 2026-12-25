// Generated from the card store by `just card header`: notes go below the end marker.
//! Spikeshot Elder {R}
//! Creature — Goblin Shaman, 1/1
//!
//! {1}{R}{R}: This creature deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (unread f510b30d927a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SpikeshotElder
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}{R}")))
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Power(Objects::This),
        })])
    .card();
