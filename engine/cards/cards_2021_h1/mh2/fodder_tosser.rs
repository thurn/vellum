// Generated from the card store by `just card header`: notes go below the end marker.
//! Fodder Tosser {3}
//! Artifact
//!
//! {T}, Discard a card: This artifact deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft 920ea40a7b0a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FodderTosser
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::discard(Filter::Any),
    ]))
    .target(&TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&deal_damage_to_any_target(2))])
    .card();
