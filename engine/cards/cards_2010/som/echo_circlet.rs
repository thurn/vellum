// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo Circlet {2}
//! Artifact — Equipment
//!
//! Equipped creature can block an additional creature each combat.
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoCirclet
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockAdditional(Objects::AttachedTo, 1),
            when: When::AsUsual,
        }),
        Ability::equip(mana("{1}")),
    ])
    .card();
