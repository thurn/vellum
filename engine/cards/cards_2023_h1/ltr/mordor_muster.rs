// Generated from the card store by `just card header`: notes go below the end marker.
//! Mordor Muster {1}{B}
//! Sorcery
//!
//! You draw a card and you lose 1 life.
//! Amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't
//! control an Army, create a 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MordorMuster
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 1),
        lose_life(you(), 1),
        amass(crate::tokens::ORCS, 1),
    ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[0, 1])
        .joined(&[Join::And, Join::Stop])])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
