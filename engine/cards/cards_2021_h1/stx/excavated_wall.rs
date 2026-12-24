// Generated from the card store by `just card header`: notes go below the end marker.
//! Excavated Wall {1}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! {1}, {T}: Mill a card. (Put the top card of your library into your graveyard.)
// End of the generated card header.
// Provisional (unread a1526d399390, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExcavatedWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&mill(you(), 1))
    ])
    .card();
