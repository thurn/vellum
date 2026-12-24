// Generated from the card store by `just card header`: notes go below the end marker.
//! Blaze {X}{R}
//! Sorcery
//!
//! Blaze deals X damage to any target.
// End of the generated card header.
// Provisional (unread 38e56ea18726, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Blaze
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .card();
