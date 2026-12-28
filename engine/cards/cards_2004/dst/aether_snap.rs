// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Snap {3}{B}{B}
//! Sorcery
//!
//! Remove all counters from all permanents and exile all tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherSnap
    .abilities(&[Ability::spell().effect(&sequence(&[
        remove_all_counters(permanents(Filter::Any)),
        exile(permanents(Filter::Token)),
    ]))])
    .card();
