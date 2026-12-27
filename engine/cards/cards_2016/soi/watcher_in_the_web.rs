// Generated from the card store by `just card header`: notes go below the end marker.
//! Watcher in the Web {4}{G}
//! Creature — Spider, 2/5
//!
//! Reach (This creature can block creatures with flying.)
//! This creature can block an additional seven creatures each combat.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WatcherInTheWeb
    .keywords(Keywords::REACH)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockAdditional(Objects::This, 7),
        when: When::AsUsual,
    })])
    .card();
