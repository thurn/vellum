// Generated from the card store by `just card header`: notes go below the end marker.
//! Optimization Annex {1}{U}
//! Artifact Creature — Borg, 1/3
//!
//! If one or more charge counters would be put on an artifact you control, that many plus one
//! charge counters are put on it instead.
// End of the generated card header.
// Provisional (unread 5295c7a67857, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OptimizationAnnex
    .abilities(&[Ability::replacing(&Replacement::counters_put(
        &Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        Some(CounterKind::Charge),
        false,
        Rewrite::Plus(1),
    ))])
    .card();
