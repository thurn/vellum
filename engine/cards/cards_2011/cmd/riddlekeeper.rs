// Generated from the card store by `just card header`: notes go below the end marker.
//! Riddlekeeper {2}{U}
//! Creature — Homunculus, 1/4
//!
//! Whenever a creature attacks you or a planeswalker you control, that creature's controller mills
//! two cards.
// End of the generated card header.
// Provisional (unread 69ca2f2265d3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::Riddlekeeper
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&mill(controller_of(that_card()), 2))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
