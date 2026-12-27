// Generated from the card store by `just card header`: notes go below the end marker.
//! Burn at the Stake {2}{R}{R}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, tap any number of untapped creatures you control.
//! Burn at the Stake deals damage to any target equal to three times the number of creatures tapped
//! this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BurnAtTheStake
    .additional_cost(&[CostPart::tap_any_number(creature())])
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            amount: Amount::Times(3, &Amount::Count(&Objects::Paid(CostAction::Tap))),
            to: Recipients::target(SpecIx::new(0)),
        })])
    .card();
