// Generated from the card store by `just card header`: notes go below the end marker.
//! Static Orb {3}
//! Artifact
//!
//! As long as this artifact is untapped, players can't untap more than two permanents during their
//! untap steps.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaticOrb
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::UntapAtMost {
            permanents: Filter::Any,
            limit: 2,
        },
        when: When::Never,
    })
    .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))])
    .card();
