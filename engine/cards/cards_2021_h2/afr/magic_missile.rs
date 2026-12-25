// Generated from the card store by `just card header`: notes go below the end marker.
//! Magic Missile {1}{R}{R}
//! Sorcery
//!
//! This spell can't be countered.
//! Magic Missile deals 3 damage divided as you choose among one, two, or three targets.
// End of the generated card header.
// Provisional (unread cd0146e7bcec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagicMissile
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell()
            .target(&TargetSpec::any_target().range(1, 3))
            .effect(&deal_divided(3)),
    ])
    .card();
