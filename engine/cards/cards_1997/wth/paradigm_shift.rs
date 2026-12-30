// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradigm Shift {1}{U}
//! Sorcery
//!
//! Exile all cards from your library. Then shuffle your graveyard into your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParadigmShift
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(library_of(&Players::You)),
        shuffle_into(you(), graveyard_of(&Players::You)),
    ]))])
    .card();
