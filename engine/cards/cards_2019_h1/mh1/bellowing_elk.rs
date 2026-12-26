// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Elk {3}{G}
//! Creature — Elk, 4/2
//!
//! As long as you had another creature enter the battlefield under your control this turn, this
//! creature has trample and indestructible.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_CREATURE: Filter = creature();

static ANOTHER_ENTERED: Condition = Condition::EnteredThisTurnUnder {
    players: Players::You,
    filter: &A_CREATURE,
    another: true,
};

pub static CARD: CardDef = Printed::BellowingElk
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(ANOTHER_ENTERED),
        modifications: &[Modification::AddKeywords(
            Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE),
        )],
    })])
    .card();
