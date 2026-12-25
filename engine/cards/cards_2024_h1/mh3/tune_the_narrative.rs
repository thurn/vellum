// Generated from the card store by `just card header`: notes go below the end marker.
//! Tune the Narrative {U}
//! Instant
//!
//! Draw a card. You get {E}{E} (two energy counters).
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuneTheNarrative
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 1),
        add_player_counters(you(), CounterKind::Energy, 2),
    ]))])
    .card();
