// Generated from the card store by `just card header`: notes go below the end marker.
//! Live Fast {2}{B}
//! Sorcery
//!
//! You draw two cards, lose 2 life, and get {E}{E} (two energy counters).
// End of the generated card header.
// Provisional (unread 54661fd6ce9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiveFast
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        lose_life(you(), 2),
        add_player_counters(you(), CounterKind::Energy, 2),
    ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[0])
        .joined(&[Join::And, Join::And])])
    .card();
