// Generated from the card store by `just card header`: notes go below the end marker.
//! Sivvi's Valor {2}{W}
//! Instant
//!
//! If you control a Plains, you may tap an untapped creature you control rather than pay this
//! spell's mana cost.
//! All damage that would be dealt to target creature this turn is dealt to you instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "All damage that would be dealt to target creature".
const TO_TARGET: &DamageMatch = &DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(Objects::Target(SpecIx::new(0)))),
    combat: None,
};

pub static CARD: CardDef = Printed::SivvisValor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::ReplaceDamage {
            matching: TO_TARGET,
            rewrite: Rewrite::DealtToPlayer(Players::You),
            duration: Duration::EndOfTurn,
        })])
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Plains),
        ]))),
        ManaCost::NONE,
        &[CostPart::tap_n(creature(), 1)],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
