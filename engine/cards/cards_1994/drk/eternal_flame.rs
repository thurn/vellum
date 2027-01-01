// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Flame {2}{R}{R}
//! Sorcery
//!
//! Eternal Flame deals X damage to target opponent or planeswalker and half X damage, rounded up,
//! to you, where X is the number of Mountains you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const MOUNTAINS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Mountain),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::EternalFlame
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::target(SpecIx::new(0)), MOUNTAINS),
                (
                    Recipients::Players(Players::You),
                    Amount::Half {
                        of: &MOUNTAINS,
                        round_up: true,
                    },
                ),
            ],
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
