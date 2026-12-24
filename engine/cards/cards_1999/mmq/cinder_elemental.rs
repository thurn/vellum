// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinder Elemental {3}{R}
//! Creature — Elemental, 2/2
//!
//! {X}{R}, {T}, Sacrifice this creature: It deals X damage to any target.
// End of the generated card header.
// Provisional (unread 2b081fbaac77, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CinderElemental
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}{R}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::any_target())
    .effect(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::X,
    })])
    .card();
