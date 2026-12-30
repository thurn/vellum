// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Maniac {1}{R}
//! Creature — Goblin, 1/1
//!
//! Whenever this creature is dealt damage, it deals that much damage to target opponent or
//! planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MoggManiac
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Carried,
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
