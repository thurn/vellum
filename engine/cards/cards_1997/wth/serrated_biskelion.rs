// Generated from the card store by `just card header`: notes go below the end marker.
//! Serrated Biskelion {3}
//! Artifact Creature — Construct, 2/2
//!
//! {T}: Put a -1/-1 counter on this creature and a -1/-1 counter on target creature.
// End of the generated card header.
// Provisional (unread bb88afea1d02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerratedBiskelion
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(this(), CounterKind::MinusOne, 1),
            add_counters(target(), CounterKind::MinusOne, 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
