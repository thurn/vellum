// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn the Tables {3}{W}{W}
//! Instant
//!
//! All combat damage that would be dealt to you this turn is dealt to target attacking creature
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COMBAT_DAMAGE_TO_YOU: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Players(Players::You)),
    combat: Some(true),
};

pub static CARD: CardDef = Printed::TurnTheTables
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&Effect::ReplaceDamage {
            matching: &COMBAT_DAMAGE_TO_YOU,
            rewrite: Rewrite::DealtTo(target()),
            duration: Duration::EndOfTurn,
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
