// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumbling Aftershocks {4}{R}
//! Enchantment
//!
//! Whenever you cast a kicked spell, you may have this enchantment deal damage to any target equal
//! to the number of times that spell was kicked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RumblingAftershocks
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked))
            .target(&TargetSpec::any_target())
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::target(vellum_card::SpecIx::new(0)),
                    amount: Amount::Paid(PaidAmount::TimesKickedOf(Objects::TriggeredOn)),
                },
            )),
    ])
    .card();
