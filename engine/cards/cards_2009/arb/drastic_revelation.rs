// Generated from the card store by `just card header`: notes go below the end marker.
//! Drastic Revelation {2}{U}{B}{R}
//! Sorcery
//!
//! Discard your hand. Draw seven cards, then discard three cards at random.
// End of the generated card header.
// Provisional (unread 41002eb29df8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrasticRevelation
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        draw(you(), 7),
        discard_at_random(you(), Amount::Fixed(3)),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Then])])
    .card();
