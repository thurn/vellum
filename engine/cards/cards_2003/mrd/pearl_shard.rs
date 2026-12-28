// Generated from the card store by `just card header`: notes go below the end marker.
//! Pearl Shard {3}
//! Artifact
//!
//! {3}, {T} or {W}, {T}: Prevent the next 2 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::PearlShard
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::OneOf(&[Cost::mana(mana("{3}")), Cost::mana(mana("{W}"))]),
        CostPart::TAP,
    ]))
    .target(&TargetSpec::any_target())
    .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 2))])
    .card();
