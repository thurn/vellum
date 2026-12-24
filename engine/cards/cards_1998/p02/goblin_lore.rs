// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Lore {1}{R}
//! Sorcery
//!
//! Draw four cards, then discard three cards at random.
// End of the generated card header.
// Provisional (unread 672466151d80, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinLore
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 4),
        discard_at_random(you(), Amount::Fixed(3)),
    ]))])
    .card();
