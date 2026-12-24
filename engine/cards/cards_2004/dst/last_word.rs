// Generated from the card store by `just card header`: notes go below the end marker.
//! Last Word {2}{U}{U}
//! Instant
//!
//! This spell can't be countered.
//! Counter target spell.
// End of the generated card header.
// Provisional (unread ab7985f73a54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastWord
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .card();
