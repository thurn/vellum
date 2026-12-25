// Generated from the card store by `just card header`: notes go below the end marker.
//! Tormented Soul {B}
//! Creature — Spirit, 1/1
//!
//! This creature can't block and can't be blocked.
// End of the generated card header.
// Provisional (unread 8a4903b3286b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TormentedSoul
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
