// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Theorist {1}{U}
//! Creature — Vedalken Rogue, 1/3
//!
//! When this creature enters, you get {E}{E}{E} (three energy counters).
//! {T}, Pay {E}: Scry 1. (Look at the top card of your library. You may put that card on the
//! bottom.)
// End of the generated card header.
// Provisional (unread d95ca05e6422, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherTheorist
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 1),
        ]))
        .effect(&scry(you(), 1)),
    ])
    .card();
