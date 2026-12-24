// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhou Yu, Chief Commander {5}{U}{U}
//! Legendary Creature — Human Soldier, 8/8
//!
//! Zhou Yu can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread 5c0056c61db5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhouYuChiefCommander
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Attack {
            attackers: Objects::This,
            unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
        },
        when: When::Never,
    })])
    .card();
