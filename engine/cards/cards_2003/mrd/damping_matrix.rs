// Generated from the card store by `just card header`: notes go below the end marker.
//! Damping Matrix {3}
//! Artifact
//!
//! Activated abilities of artifacts and creatures can't be activated unless they're mana abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DampingMatrix
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::ActivateAbilities {
            sources: AbilitySources::Matching(Filter::Types(
                Types::ARTIFACT.union(Types::CREATURE),
            )),
            mana_abilities: false,
        },
        when: When::Never,
    })])
    .card();
