// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrown Arch {1}{G}
//! Creature — Plant Wall, 0/4
//!
//! Defender
//! {T}: You gain 1 life.
//! {2}, Sacrifice this creature: Learn. (You may reveal a Lesson card you own from outside the game
//! and put it into your hand, or discard a card to draw a card.)
// End of the generated card header.
// Phase draft 8476fa325169: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OvergrownArch
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&learn()),
    ])
    .card();
