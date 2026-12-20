// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Heralds {3}{W}
//! Creature — Human Soldier, 2/4
//!
//! {3}{U}, {T}: Draw a card.
// End of the generated card header.
// Phase draft da315d55c257: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishHeralds
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
    ])
    .card();
