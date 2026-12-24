// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Mine {1}
//! Artifact
//!
//! {4}: Put a pressure counter on this artifact.
//! {T}, Sacrifice this artifact: It deals damage equal to the number of pressure counters on it to
//! any target.
// End of the generated card header.
// Provisional (unread ce098a9b1874, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MagmaMine
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}"))).effect(&add_counters(
            this(),
            CounterKind::Pressure,
            1,
        )),
        Ability::activated(tap_and_sacrifice())
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Counters(Objects::This, CounterKind::Pressure),
            }),
    ])
    .card();
