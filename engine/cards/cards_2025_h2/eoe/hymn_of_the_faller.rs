// Generated from the card store by `just card header`: notes go below the end marker.
//! Hymn of the Faller {1}{B}
//! Sorcery
//!
//! Surveil 1, then you draw a card and lose 1 life. (To surveil 1, look at the top card of your
//! library. You may put it into your graveyard.)
//! Void — If a nonland permanent left the battlefield this turn or a spell was warped this turn,
//! draw another card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HymnOfTheFaller
    .abilities(&[Ability::spell().effect(&sequence(&[
        surveil(you(), 1),
        draw(you(), 1),
        lose_life(you(), 1),
        if_then(Condition::VOID, &draw(you(), 1)),
    ]))])
    .card();
