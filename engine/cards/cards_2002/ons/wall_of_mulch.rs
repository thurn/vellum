// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Mulch {1}{G}
//! Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! {G}, Sacrifice a Wall: Draw a card.
// End of the generated card header.
// Phase draft 800097da8fdb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfMulch
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Wall))],
    ))
    .effect(&draw(you(), 1))])
    .card();
