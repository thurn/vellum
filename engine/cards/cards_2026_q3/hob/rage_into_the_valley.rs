// Generated from the card store by `just card header`: notes go below the end marker.
//! Rage into the Valley {2}{B}
//! Sorcery
//!
//! You draw a card and lose 1 life.
//! Amass Goblins 2. (Put two +1/+1 counters on an Army you control. It's also a Goblin. If you
//! don't control an Army, create a 0/0 black Goblin Army creature token first.)
// End of the generated card header.
// Provisional (unread 26f03995c446, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RageIntoTheValley
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 1),
        lose_life(you(), 1),
        amass(crate::tokens::GOBLINS, 2),
    ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[0])
        .joined(&[Join::And, Join::Stop])])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);
