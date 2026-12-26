// Generated from the card store by `just card header`: notes go below the end marker.
//! Juntu Stakes {2}
//! Artifact
//!
//! Creatures with power 1 or less don't untap during their controllers' untap steps.
// End of the generated card header.
// Provisional (unread e2df5d9d46b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JuntuStakes
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapInUntapStep(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_most(1),
        ]))),
        when: When::Never,
    })])
    .card();
