// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunting Misery {1}{B}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, exile X creature cards from your graveyard.
//! Haunting Misery deals X damage to target player or planeswalker.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HauntingMisery
    .additional_cost(&[CostPart::exile_x_from_graveyard(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .card();
