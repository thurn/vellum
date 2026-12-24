// Generated from the card store by `just card header`: notes go below the end marker.
//! Tar Pitcher {3}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! {T}, Sacrifice a Goblin: This creature deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread ff12ac825e96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TarPitcher
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Subtype(Subtype::Goblin)),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
