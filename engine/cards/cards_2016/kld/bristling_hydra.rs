// Generated from the card store by `just card header`: notes go below the end marker.
//! Bristling Hydra {2}{G}{G}
//! Creature — Hydra, 4/3
//!
//! When this creature enters, you get {E}{E}{E} (three energy counters).
//! Pay {E}{E}{E}: Put a +1/+1 counter on this creature. It gains hexproof until end of turn.
// End of the generated card header.
// Provisional (unread 4f3864cb17e7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BristlingHydra
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            3,
        )]))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
