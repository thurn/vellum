// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperial Seal {B}
//! Sorcery
//!
//! Search your library for a card, then shuffle and put that card on top. You lose 2 life.
// End of the generated card header.
// Provisional (unread 65d2d9b8e63b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperialSeal
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), Filter::Any, Found::OnTopAfterShuffle),
        lose_life(you(), 2),
    ]))])
    .card();
