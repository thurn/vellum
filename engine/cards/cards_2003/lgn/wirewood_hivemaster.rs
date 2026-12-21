// Generated from the card store by `just card header`: notes go below the end marker.
//! Wirewood Hivemaster {1}{G}
//! Creature — Elf, 1/1
//!
//! Whenever another nontoken Elf enters, you may create a 1/1 green Insect creature token.
// End of the generated card header.
// Phase draft 914e29e32155: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Wirewood Hivemaster
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Not(&Filter::Token),
    ])),
);
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::WirewoodHivemaster
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &create_tokens(you(), &INSECT, 1)))
    ])
    .card()
    .creating(&[&INSECT]);
