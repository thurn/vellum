// Generated from the card store by `just card header`: notes go below the end marker.
//! Juri, Master of the Revue {B}{R}
//! Legendary Creature — Human Shaman, 1/1
//!
//! Whenever you sacrifice a permanent, put a +1/+1 counter on Juri.
//! When Juri dies, it deals damage equal to its power to any target.
// End of the generated card header.
// Phase draft 107c8c3834e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::JuriMasterOfTheRevue
    .abilities(&[
        Ability::triggered(
            &const { Trigger::sacrifices(Players::You, vellum_card::Subject::A(Filter::Any)) },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            }),
    ])
    .card();
