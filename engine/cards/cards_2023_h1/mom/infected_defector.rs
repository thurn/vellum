// Generated from the card store by `just card header`: notes go below the end marker.
//! Infected Defector {4}{W}
//! Creature — Phyrexian Knight, 4/3
//!
//! When this creature dies, incubate 3. (Create an Incubator token with three +1/+1 counters on it
//! and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (unread 72b61b38420c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfectedDefector
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .effect(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(3))))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
