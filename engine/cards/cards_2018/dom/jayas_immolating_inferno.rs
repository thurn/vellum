// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaya's Immolating Inferno {X}{R}{R}
//! Legendary Sorcery
//!
//! (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
//! Jaya's Immolating Inferno deals X damage to each of up to three targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::JayasImmolatingInferno
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(0, 3))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .card();
