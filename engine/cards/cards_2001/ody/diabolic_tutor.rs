// Generated from the card store by `just card header`: notes go below the end marker.
//! Diabolic Tutor {2}{B}{B}
//! Sorcery
//!
//! Search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 560084bea42f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiabolicTutor
    .abilities(&[Ability::spell().effect(&search(you(), Filter::Any, Found::ToHand))])
    .card();
