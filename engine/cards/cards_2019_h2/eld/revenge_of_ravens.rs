// Generated from the card store by `just card header`: notes go below the end marker.
//! Revenge of Ravens {3}{B}
//! Enchantment
//!
//! Whenever a creature attacks you or a planeswalker you control, that creature's controller loses
//! 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::RevengeOfRavens
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(controller_of(that_card()), 1),
        gain_life(you(), 1),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
