// Generated from the card store by `just card header`: notes go below the end marker.
//! Mister Fantastic, Reed Richards {3}{U}
//! Legendary Creature — Human Scientist Hero, 2/4
//!
//! Reach
//! Whenever one or more tokens you control enter, you may draw a card.
// End of the generated card header.
// Provisional (unread 87fa2d6d8fbf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
)
.batched();

pub static CARD: CardDef = Printed::MisterFantasticReedRichards
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1)))])
    .card();
