// Generated from the card store by `just card header`: notes go below the end marker.
//! Inescapable Blaze {4}{R}{R}
//! Instant
//!
//! This spell can't be countered.
//! Inescapable Blaze deals 6 damage to any target.
// End of the generated card header.
// Provisional (unread f4b0f34b4a20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InescapableBlaze
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(6)),
    ])
    .card();
