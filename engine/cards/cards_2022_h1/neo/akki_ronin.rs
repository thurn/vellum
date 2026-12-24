// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Ronin {1}{R}
//! Creature — Goblin Samurai, 1/3
//!
//! Whenever a Samurai or Warrior you control attacks alone, you may discard a card. If you do, draw
//! a card.
// End of the generated card header.
// Provisional (unread af5f46fbc0f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Samurai),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Warrior),
            Filter::Whose(&Players::You),
        ]),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::AkkiRonin
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(Condition::Did, &draw(you(), 1)),
    ]))])
    .card();
