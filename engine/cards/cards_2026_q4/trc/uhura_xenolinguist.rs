// Generated from the card store by `just card header`: notes go below the end marker.
//! Uhura, Xenolinguist {4}{U}
//! Legendary Creature — Human Officer, 3/4
//!
//! Whenever a non-Human creature enters, you may pay {1}. If you do, draw a card.
// End of the generated card header.
// Phase draft ae4beae9de57: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Subtype(Subtype::Human)),
    ])),
);

pub static CARD: CardDef = Printed::UhuraXenolinguist
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &draw(you(), 1)),
    ]))])
    .card();
