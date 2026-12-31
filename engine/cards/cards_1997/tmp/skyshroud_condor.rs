// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Condor {1}{U}
//! Creature — Bird, 2/2
//!
//! Cast this spell only if you've cast another spell this turn.
//! Flying
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudCondor
    .keywords(Keywords::FLYING)
    .cast_only_if(&Condition::CAST_ANOTHER_SPELL_THIS_TURN)
    .card();
