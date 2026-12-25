// Generated from the card store by `just card header`: notes go below the end marker.
//! Extinguish the Light {2}{B}{B}
//! Instant
//!
//! Destroy target creature or planeswalker. If its mana value was 3 or less, you gain 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtinguishTheLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::Fixed(3),
                ),
                &gain_life(you(), 3),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
