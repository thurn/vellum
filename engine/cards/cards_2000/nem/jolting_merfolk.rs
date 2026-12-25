// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolting Merfolk {2}{U}{U}
//! Creature — Merfolk, 2/2
//!
//! Fading 4 (This creature enters with four fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
//! Remove a fade counter from this creature: Tap target creature.
// End of the generated card header.
// Provisional (unread 5f328843f88c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoltingMerfolk
    .abilities(&[
        Ability::fading(4),
        Ability::fading_upkeep(),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Fade)]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();
