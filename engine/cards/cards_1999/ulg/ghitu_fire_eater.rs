// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu Fire-Eater {2}{R}
//! Creature — Human Nomad, 2/2
//!
//! {T}, Sacrifice this creature: It deals damage equal to its power to any target.
// End of the generated card header.
// Phase draft 417567be88b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
