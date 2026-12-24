// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigean Hydropon {1}{G}{U}
//! Creature — Plant Mutant, 0/0
//!
//! Graft 5 (This creature enters with five +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! This creature can't attack or block.
// End of the generated card header.
// Provisional (unread d55b827799df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigeanHydropon
    .abilities(&[
        Ability::graft(5),
        Ability::graft_move(),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        }),
    ])
    .card();
