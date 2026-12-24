// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrown Arch {1}{G}
//! Creature — Plant Wall, 0/4
//!
//! Defender
//! {T}: You gain 1 life.
//! {2}, Sacrifice this creature: Learn. (You may reveal a Lesson card you own from outside the game
//! and put it into your hand, or discard a card to draw a card.)
// End of the generated card header.
// Provisional (unread 8476fa325169, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OvergrownArch
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&learn()),
    ])
    .card();
