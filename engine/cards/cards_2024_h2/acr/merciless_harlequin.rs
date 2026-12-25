// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Harlequin {2}{B}
//! Creature — Human Assassin, 2/1
//!
//! Freerunning {1}{B} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! When this creature enters, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessHarlequin
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 1),
        lose_life(you(), 1),
    ]))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{1}{B}"),
    )])
    .card();
