// Generated from the card store by `just card header`: notes go below the end marker.
//! Meekstone {1}
//! Artifact
//!
//! Creatures with power 3 or greater don't untap during their controllers' untap steps.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Meekstone
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapInUntapStep(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_least(3),
        ]))),
        when: When::Never,
    })])
    .card();
