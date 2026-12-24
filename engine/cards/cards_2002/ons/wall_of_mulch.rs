// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Mulch {1}{G}
//! Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! {G}, Sacrifice a Wall: Draw a card.
// End of the generated card header.
// Provisional (unread 800097da8fdb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfMulch
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Wall))],
    ))
    .effect(&draw(you(), 1))])
    .card();
