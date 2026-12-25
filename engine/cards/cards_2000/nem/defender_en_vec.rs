// Generated from the card store by `just card header`: notes go below the end marker.
//! Defender en-Vec {3}{W}
//! Creature — Human Cleric, 2/4
//!
//! Fading 4 (This creature enters with four fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
//! Remove a fade counter from this creature: Prevent the next 2 damage that would be dealt to any
//! target this turn.
// End of the generated card header.
// Provisional (unread 636eab553dea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::DefenderEnVec
    .abilities(&[
        Ability::fading(4),
        Ability::fading_upkeep(),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Fade)]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2)),
    ])
    .card();
