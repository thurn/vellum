// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu Fire-Eater {2}{R}
//! Creature — Human Nomad, 2/2
//!
//! {T}, Sacrifice this creature: It deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (unread 417567be88b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GhituFireEater
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Power(Objects::This),
        })])
    .card();
