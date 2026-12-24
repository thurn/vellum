// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartwood Giant {3}{G}{G}
//! Creature — Giant, 4/4
//!
//! {T}, Sacrifice a Forest: This creature deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread ac7ebe5cd867, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartwoodGiant
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Subtype(Subtype::Forest)),
    ]))
    .target(&TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&deal_damage_to_any_target(2))])
    .card();
