// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyberman Patrol {2}
//! Artifact Creature — Cyberman, 2/2
//!
//! Artifact creatures you control have afflict 3. (Whenever a creature with afflict 3 becomes
//! blocked, defending player loses 3 life.)
// End of the generated card header.
// Provisional (unread 125fdad114f8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CybermanPatrol
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::afflict(3)])
    .card();
