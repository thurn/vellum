// Generated from the card store by `just card header`: notes go below the end marker.
//! Rogue Refiner {1}{G}{U}
//! Creature — Human Rogue, 3/2
//!
//! When this creature enters, draw a card and you get {E}{E} (two energy counters).
// End of the generated card header.
// Provisional (unread d73f9e078a98, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RogueRefiner
    .abilities(&[when_enters(&sequence(&[
        draw(you(), 1),
        add_player_counters(you(), CounterKind::Energy, 2),
    ]))])
    .wordings(&[Wording::of(0).says_you_at(&[1]).joined(&[Join::And])])
    .card();
