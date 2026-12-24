// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Heralds {3}{W}
//! Creature — Human Soldier, 2/4
//!
//! {3}{U}, {T}: Draw a card.
// End of the generated card header.
// Provisional (unread da315d55c257, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishHeralds
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
    ])
    .card();
