// Generated from the card store by `just card header`: notes go below the end marker.
//! Diamond Knight {3}
//! Artifact Creature — Knight, 1/1
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! As this creature enters, choose a color.
//! Whenever you cast a spell of the chosen color, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiamondKnight
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Chosen(ChosenKind::Color),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
