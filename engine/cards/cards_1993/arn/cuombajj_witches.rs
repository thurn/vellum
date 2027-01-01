// Generated from the card store by `just card header`: notes go below the end marker.
//! Cuombajj Witches {B}{B}
//! Creature — Human Wizard, 1/3
//!
//! {T}: This creature deals 1 damage to any target and 1 damage to any target of an opponent's
//! choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CuombajjWitches
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .targeting(&[
            TargetSpec::any_target(),
            TargetSpec::any_target_of_opponents_choice(),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::target(SpecIx::new(0)), Amount::Fixed(1)),
                (Recipients::target(SpecIx::new(1)), Amount::Fixed(1)),
            ],
        }))])
    .card();
