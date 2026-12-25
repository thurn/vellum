// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichorclaw Myr {2}
//! Artifact Creature — Phyrexian Myr, 1/1
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! Whenever this creature becomes blocked, it gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 70f190150a19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchorclawMyr
    .keywords(Keywords::INFECT)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
