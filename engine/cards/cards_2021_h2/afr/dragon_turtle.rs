// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Turtle {1}{U}{U}
//! Creature — Dragon Turtle, 3/5
//!
//! Flash
//! Drag Below — When this creature enters, tap it and up to one target creature an opponent
//! controls. They don't untap during their controllers' next untap steps.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonTurtle
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(this()),
            Effect::Tap(target()),
            skip_next_untap(this()),
            skip_next_untap(target()),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Drag Below")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
