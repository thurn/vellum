// Generated from the card store by `just card header`: notes go below the end marker.
//! Diabolic Tutor {2}{B}{B}
//! Sorcery
//!
//! Search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Phase draft 560084bea42f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiabolicTutor
    .abilities(&[Ability::spell().effect(&search(you(), Filter::Any, Found::ToHand))])
    .card();
