// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Temper {2}{R}
//! Instant
//!
//! Dark Temper deals 2 damage to target creature. If you control a black permanent, destroy the
//! creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkTemper
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Colors(Colors::BLACK),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &destroy(target()),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::The(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
