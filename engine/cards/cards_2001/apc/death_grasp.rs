// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Grasp {X}{W}{B}
//! Sorcery
//!
//! Death Grasp deals X damage to any target. You gain X life.
// End of the generated card header.
// Provisional (unread 2be73becc17f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DeathGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::X,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
