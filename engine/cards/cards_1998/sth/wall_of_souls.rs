// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Souls {1}{B}
//! Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! Whenever this creature is dealt combat damage, it deals that much damage to target opponent or
//! planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::WallOfSouls
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::is_dealt_damage(vellum_card::Subject::This, true))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrOpponent,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
