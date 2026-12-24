// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence of Orthodoxy {3}{W}{W}
//! Creature — Phyrexian, 3/3
//!
//! Flying
//! Whenever this creature or another Phyrexian you control enters, incubate 2. (Create an Incubator
//! token with two +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0
//! Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (unread d291ec7678c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Phyrexian),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::EssenceOfOrthodoxy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .effect(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2))))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
