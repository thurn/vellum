// Generated from the card store by `just card header`: notes go below the end marker.
//! Captured Sunlight {2}{G}{W}
//! Sorcery
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! You gain 4 life.
// End of the generated card header.
// Provisional (unread 048102fff299, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapturedSunlight
    .abilities(&[
        Ability::cascade(),
        Ability::spell().effect(&gain_life(you(), 4)),
    ])
    .card();
