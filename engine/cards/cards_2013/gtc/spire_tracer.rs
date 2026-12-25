// Generated from the card store by `just card header`: notes go below the end marker.
//! Spire Tracer {G}
//! Creature — Elf Scout, 1/1
//!
//! This creature can't be blocked except by creatures with flying or reach.
// End of the generated card header.
// Provisional (unread 2dde328df084, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpireTracer
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::AnyOf(&[
            Filter::Keywords(Keywords::FLYING),
            Filter::Keywords(Keywords::REACH),
        ])),
    ))])
    .card();
