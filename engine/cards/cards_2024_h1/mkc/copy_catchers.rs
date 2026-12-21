// Generated from the card store by `just card header`: notes go below the end marker.
//! Copy Catchers {1}{U}
//! Creature — Faerie, 2/1
//!
//! Flying
//! Whenever you surveil, you may pay {1}{U}. If you do, create a token that's a copy of this
//! creature.
// End of the generated card header.
// Phase draft e64b2a1a898f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
