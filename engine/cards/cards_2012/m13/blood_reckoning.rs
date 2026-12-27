// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Reckoning {3}{B}
//! Enchantment
//!
//! Whenever a creature attacks you or a planeswalker you control, that creature's controller loses
//! 1 life.
// End of the generated card header.
// Provisional (unread c9ced6a977a7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::BloodReckoning
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&lose_life(controller_of(that_card()), 1))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
