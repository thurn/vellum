// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Compleation {1}{B}
//! Enchantment
//!
//! When this enchantment enters, incubate 3. (Create an Incubator token with three +1/+1 counters
//! on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! Whenever a Phyrexian you control dies, surveil 1. (Look at the top card of your library. You may
//! put that card into your graveyard.)
// End of the generated card header.
// Provisional (unread f91697feffff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Phyrexian),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GiftOfCompleation
    .abilities(&[
        when_enters(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(3)))),
        Ability::triggered(&TRIGGER_0).effect(&surveil(you(), 1)),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
