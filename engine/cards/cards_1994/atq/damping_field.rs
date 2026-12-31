// Generated from the card store by `just card header`: notes go below the end marker.
//! Damping Field {2}{W}
//! Enchantment
//!
//! Players can't untap more than one artifact during their untap steps.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DampingField
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::UntapAtMost {
            permanents: Filter::Types(Types::ARTIFACT),
            limit: 1,
        },
        when: When::Never,
    })])
    .card();
