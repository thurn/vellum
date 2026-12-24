// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksmith Genius {2}{R}
//! Creature — Human Artificer, 3/2
//!
//! Whenever an artifact you control enters, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread d566cdad961a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::QuicksmithGenius
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
