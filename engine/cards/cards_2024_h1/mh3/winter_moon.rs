// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter Moon {2}
//! Artifact
//!
//! Players can't untap more than one nonbasic land during their untap steps.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONBASIC_LAND: Filter =
    Filter::All(&[land(), Filter::Not(&Filter::Supertypes(Supertypes::BASIC))]);

pub static CARD: CardDef = Printed::WinterMoon
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::UntapAtMost {
            permanents: NONBASIC_LAND,
            limit: 1,
        },
        when: When::Never,
    })])
    .card();
