// Generated from the card store by `just card header`: notes go below the end marker.
//! Emerald Dragon {4}{G}{G}
//! Creature — Dragon, 4/4
//!
//! Flying, trample
//!
//! Dissonant Wave {2}{G}
//! Instant — Adventure
//!
//! Counter target activated or triggered ability from a noncreature source. (Then exile this card.
//! You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::EmeraldDragon,
    PrintedShape::EmeraldDragon,
    &[
        Printed::EmeraldDragon.keywords(Keywords::FLYING.union(Keywords::TRAMPLE)),
        Printed::DissonantWave.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Ability,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&counter(target()))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
