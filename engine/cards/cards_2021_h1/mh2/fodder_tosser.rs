// Generated from the card store by `just card header`: notes go below the end marker.
//! Fodder Tosser {3}
//! Artifact
//!
//! {T}, Discard a card: This artifact deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 920ea40a7b0a, rulings, ui): `just set debt` says what is left to settle.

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
