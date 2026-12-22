// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Seal {B}
//! Sorcery
//!
//! Search your library for a card, then shuffle and put that card on top. You lose 2 life.
// End of the generated card header.
// Phase draft 65d2d9b8e63b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperialSeal
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), Filter::Any, Found::OnTopAfterShuffle),
        lose_life(you(), 2),
    ]))])
    .card();
