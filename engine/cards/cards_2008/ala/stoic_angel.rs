// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoic Angel {1}{G}{W}{U}
//! Creature — Angel, 3/4
//!
//! Flying, vigilance
//! Players can't untap more than one creature during their untap steps.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoicAngel
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::UntapAtMost {
            permanents: Filter::Types(Types::CREATURE),
            limit: 1,
        },
        when: When::Never,
    })])
    .card();
