// Generated from the card store by `just card header`: notes go below the end marker.
//! Kozilek's Sentinel {1}{R}
//! Creature — Eldrazi Drone, 1/4
//!
//! Devoid (This card has no color.)
//! Whenever you cast a colorless spell, this creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread a400983946a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KozileksSentinel
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colorless)).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
