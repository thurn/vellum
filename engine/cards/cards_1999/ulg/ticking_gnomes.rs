// Generated from the card store by `just card header`: notes go below the end marker.
//! Ticking Gnomes {3}
//! Artifact Creature — Gnome, 3/3
//!
//! Echo {3} (At the beginning of your upkeep, if this came under your control since the beginning
//! of your last upkeep, sacrifice it unless you pay its echo cost.)
//! Sacrifice this creature: It deals 1 damage to any target.
// End of the generated card header.
// Phase draft 2c3e402f3b9f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TickingGnomes
    .abilities(&[
        Ability::echo(mana("{3}")),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
