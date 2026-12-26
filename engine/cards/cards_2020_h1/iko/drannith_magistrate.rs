// Generated from the card store by `just card header`: notes go below the end marker.
//! Drannith Magistrate {1}{W}
//! Creature — Human Wizard, 1/3
//!
//! Your opponents can't cast spells from anywhere other than their hands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrannithMagistrate
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::CastFromZone {
            zones: ZoneSet::GRAVEYARD
                .union(ZoneSet::EXILE)
                .union(ZoneSet::of(Zone::Library))
                .union(ZoneSet::of(Zone::Command)),
            spells: Filter::Any,
        },
        when: When::Never,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
