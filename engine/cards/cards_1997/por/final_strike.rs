// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Strike {2}{B}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Final Strike deals damage to target opponent or planeswalker equal to the sacrificed creature's
//! power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FinalStrike
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        })])
    .card();
