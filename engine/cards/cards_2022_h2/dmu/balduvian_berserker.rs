// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Berserker {2}{R}
//! Creature — Kor Berserker, 1/3
//!
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
//! When this creature dies, it deals damage equal to its power to any target.
// End of the generated card header.
// Phase draft 2e65cba3ccbe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BalduvianBerserker
    .abilities(&[
        Ability::enlist(),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
