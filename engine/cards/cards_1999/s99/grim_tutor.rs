// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Tutor {1}{B}{B}
//! Sorcery
//!
//! Search your library for a card, put that card into your hand, then shuffle. You lose 3 life.
// End of the generated card header.
// Provisional (unread cff9bbf38917, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimTutor
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), Filter::Any, Found::ToHand),
        lose_life(you(), 3),
    ]))])
    .card();
