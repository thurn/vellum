// Generated from the card store by `just card header`: notes go below the end marker.
//! Gigantic Big Bear {5}{G}{G}
//! Creature — Bear, 10/7
//!
//! This spell can't be countered.
//! Hexproof, haste
// End of the generated card header.
// Provisional (unread 7a5db405dab9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiganticBigBear
    .keywords(Keywords::HASTE.union(Keywords::HEXPROOF))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::Counter(Objects::This),
        when: When::Never,
    })])
    .card();
