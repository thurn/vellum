// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhystic Tutor {2}{B}
//! Sorcery
//!
//! Unless any player pays {2}, search your library for a card, put that card into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhysticTutor
    .abilities(&[Ability::spell().effect(&unless_any(
        &search(you(), Filter::Any, Found::ToHand),
        each_player(),
        Cost::mana(mana("{2}")),
    ))])
    .card();
