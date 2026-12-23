// Generated from the card store by `just card header`: notes go below the end marker.
//! Tar Pitcher {3}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! {T}, Sacrifice a Goblin: This creature deals 2 damage to any target.
// End of the generated card header.
// Phase draft ff12ac825e96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TarPitcher
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Subtype(Subtype::Goblin)),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
