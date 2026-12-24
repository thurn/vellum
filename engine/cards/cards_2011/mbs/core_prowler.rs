// Generated from the card store by `just card header`: notes go below the end marker.
//! Core Prowler {4}
//! Artifact Creature — Phyrexian Horror, 2/2
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! When this creature dies, proliferate. (Choose any number of permanents and/or players, then give
//! each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread d7b10edc5b41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoreProwler
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&Effect::Proliferate)])
    .card();
