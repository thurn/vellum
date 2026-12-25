// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmer of Genius {3}{U}
//! Instant
//!
//! Scry 2, then draw two cards. You get {E}{E} (two energy counters).
// End of the generated card header.
// Provisional (unread 88af93e1a915, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlimmerOfGenius
    .abilities(&[Ability::spell().effect(&sequence(&[
        scry(you(), 2),
        draw(you(), 2),
        add_player_counters(you(), CounterKind::Energy, 2),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();
