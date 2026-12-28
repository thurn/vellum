// Generated from the card store by `just card header`: notes go below the end marker.
//! Mycosynth Golem {11}
//! Artifact Creature — Golem, 4/5
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! Artifact creature spells you cast have affinity for artifacts. (They cost {1} less to cast for
//! each artifact you control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACT_CREATURE_SPELLS_HAVE_AFFINITY: RuleChange = RuleChange::spell_costs(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
    SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])))),
);

pub static CARD: CardDef = Printed::MycosynthGolem
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::rule_change(&ARTIFACT_CREATURE_SPELLS_HAVE_AFFINITY),
    ])
    .card();
