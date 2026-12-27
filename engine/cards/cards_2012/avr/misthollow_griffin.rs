// Generated from the card store by `just card header`: notes go below the end marker.
//! Misthollow Griffin {2}{U}{U}
//! Creature — Griffin, 3/3
//!
//! Flying
//! You may cast this card from exile.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MisthollowGriffin
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::FromExile])
    .card();
