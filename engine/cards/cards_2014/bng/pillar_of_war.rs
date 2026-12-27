// Generated from the card store by `just card header`: notes go below the end marker.
//! Pillar of War {3}
//! Artifact Creature — Golem, 3/3
//!
//! Defender
//! As long as this creature is enchanted, it can attack as though it didn't have defender.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PillarOfWar
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This))
            .only_if(&Condition::Is(this(), Filter::Enchanted { ours: false })),
    ])
    .card();
