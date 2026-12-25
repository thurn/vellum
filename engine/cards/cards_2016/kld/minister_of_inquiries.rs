// Generated from the card store by `just card header`: notes go below the end marker.
//! Minister of Inquiries {U}
//! Creature — Vedalken Advisor, 1/2
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! {T}, Pay {E}: Target player mills three cards.
// End of the generated card header.
// Provisional (unread 001ededa32a6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinisterOfInquiries
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::PayCounters(CounterKind::Energy, 1),
        ]))
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 3)),
    ])
    .card();
