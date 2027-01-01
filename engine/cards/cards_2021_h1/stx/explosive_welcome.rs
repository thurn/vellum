// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Welcome {7}{R}
//! Instant
//!
//! Explosive Welcome deals 5 damage to any target and 3 damage to any other target. Add {R}{R}{R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ExplosiveWelcome
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::any_target(),
            TargetSpec::any_target().distinct(),
        ])
        .effect(&sequence(&[
            Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::target(SpecIx::new(0)), Amount::Fixed(5)),
                    (Recipients::target(SpecIx::new(1)), Amount::Fixed(3)),
                ],
            }),
            add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(3)),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
