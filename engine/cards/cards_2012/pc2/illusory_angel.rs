// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusory Angel {2}{U}
//! Creature — Angel Illusion, 4/4
//!
//! Cast this spell only if you've cast another spell this turn.
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusoryAngel
    .keywords(Keywords::FLYING)
    .cast_only_if(&Condition::CAST_ANOTHER_SPELL_THIS_TURN)
    .card();
