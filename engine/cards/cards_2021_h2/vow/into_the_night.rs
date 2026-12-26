// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Night {3}{R}
//! Sorcery
//!
//! It becomes night. Discard any number of cards, then draw that many cards plus one.
// End of the generated card header.
// Provisional (unread 1c905fdd0725, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoTheNight
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ItBecomes(TimeOfDay::Night),
        discard_up_to(you(), 255),
        Effect::Draw {
            player: you(),
            count: Amount::Plus(1, &Amount::ThatMany),
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();
