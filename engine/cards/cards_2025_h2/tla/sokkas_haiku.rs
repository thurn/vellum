// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokka's Haiku {3}{U}{U}
//! Instant — Lesson
//!
//! Counter target spell.
//! Draw a card, then mill three cards.
//! Untap target land.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SokkasHaiku
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::spell(),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&sequence(&[
            counter(target()),
            draw(you(), 1),
            mill(you(), 3),
            Effect::Untap(nth_target(1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
