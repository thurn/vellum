// Generated from the card store by `just card header`: notes go below the end marker.
//! Isperia, Supreme Judge {2}{W}{W}{U}{U}
//! Legendary Creature — Sphinx, 6/4
//!
//! Flying
//! Whenever a creature attacks you or a planeswalker you control, you may draw a card.
// End of the generated card header.
// Provisional (unread 29ac0a7af342, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingYouOrYourPlaneswalkers,
    ])),
);

pub static CARD: CardDef = Printed::IsperiaSupremeJudge
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1)))])
    .card();
