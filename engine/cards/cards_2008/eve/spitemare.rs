// Generated from the card store by `just card header`: notes go below the end marker.
//! Spitemare {2}{R/W}{R/W}
//! Creature — Elemental, 3/3
//!
//! Whenever this creature is dealt damage, it deals that much damage to any target.
// End of the generated card header.
// Provisional (unread 848a4a7d013f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Spitemare
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Carried,
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
