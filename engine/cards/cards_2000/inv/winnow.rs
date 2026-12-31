// Generated from the card store by `just card header`: notes go below the end marker.
//! Winnow {1}{W}
//! Instant
//!
//! Destroy target nonland permanent if another permanent with the same name is on the battlefield.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Winnow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))
        .effect(&sequence(&[
            if_then(
                Condition::Is(target(), Filter::SharesNameWithAnother(&Filter::Any)),
                &destroy(target()),
            ),
            draw(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
