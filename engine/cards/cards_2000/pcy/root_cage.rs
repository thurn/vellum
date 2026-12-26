// Generated from the card store by `just card header`: notes go below the end marker.
//! Root Cage {1}{G}
//! Enchantment
//!
//! Mercenaries don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread 8f43699e77a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootCage
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapInUntapStep(permanents(Filter::Subtype(Subtype::Mercenary))),
        when: When::Never,
    })])
    .card();
