// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Tutor {2}{B}
//! Sorcery
//!
//! Search your library for a card, then shuffle and put that card on top. You lose 2 life.
// End of the generated card header.
// Phase draft abbdb06839a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CruelTutor
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), Filter::Any, Found::OnTopAfterShuffle),
        lose_life(you(), 2),
    ]))])
    .card();
