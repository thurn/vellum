// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Strix {2}{U}
//! Creature — Bird Illusion, 3/2
//!
//! Flying
//! When this creature becomes the target of a spell, sacrifice it.
//! When this creature dies, learn. (You may reveal a Lesson card you own from outside the game and
//! put it into your hand, or discard a card to draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamStrix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpell,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&sacrifice(this())),
        Ability::triggered(&Trigger::DIES).effect(&learn()),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
