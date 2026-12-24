// Generated from the card store by `just card header`: notes go below the end marker.
//! Skarrgan Skybreaker {4}{R}{R}{G}
//! Creature — Giant Shaman, 3/3
//!
//! Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1
//! counters on it.)
//! {1}, Sacrifice this creature: It deals damage equal to its power to any target.
// End of the generated card header.
// Phase draft 69b8b930c3fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SkarrganSkybreaker
    .abilities(&[
        Ability::bloodthirst(3),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
