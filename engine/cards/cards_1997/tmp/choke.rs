// Generated from the card store by `just card header`: notes go below the end marker.
//! Choke {2}{G}
//! Enchantment
//!
//! Islands don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread 24c3d79383ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Choke
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapInUntapStep(permanents(Filter::Subtype(Subtype::Island))),
        when: When::Never,
    })])
    .card();
