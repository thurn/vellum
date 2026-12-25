// Generated from the card store by `just card header`: notes go below the end marker.
//! Putrefax {3}{G}{G}
//! Creature — Phyrexian Horror, 5/3
//!
//! Trample, haste
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! At the beginning of the end step, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 61eede888f41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Putrefax
    .keywords(
        Keywords::HASTE
            .union(Keywords::INFECT)
            .union(Keywords::TRAMPLE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();
