// Generated from the card store by `just card header`: notes go below the end marker.
//! Copy Catchers {1}{U}
//! Creature — Faerie, 2/1
//!
//! Flying
//! Whenever you surveil, you may pay {1}{U}. If you do, create a token that's a copy of this
//! creature.
// End of the generated card header.
// Provisional (unread e64b2a1a898f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CopyCatchers
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::surveils(Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{1}{U}")),
            if_then(if_you_do(), &create_copy(you(), this())),
        ])),
    ])
    .card();
