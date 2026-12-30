// Generated from the card store by `just card header`: notes go below the end marker.
//! Fog Patch {1}{G}
//! Instant
//!
//! Cast this spell only during the declare blockers step.
//! Attacking creatures become blocked. (This spell works on creatures that can't be blocked.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FogPatch
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::Step(TurnStep::DeclareBlockers),
    })
    .abilities(&[
        Ability::spell().effect(&become_blocked(permanents(Filter::All(&[
            creature(),
            Filter::Attacking,
        ])))),
    ])
    .card();
