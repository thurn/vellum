// Generated from the card store by `just card header`: notes go below the end marker.
//! Foriysian Interceptor {3}{W}
//! Creature — Human Soldier, 0/5
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Defender
//! This creature can block an additional creature each combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForiysianInterceptor
    .keywords(Keywords::DEFENDER.union(Keywords::FLASH))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockAdditional(Objects::This, 1),
        when: When::AsUsual,
    })])
    .card();
