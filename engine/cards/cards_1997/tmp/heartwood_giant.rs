// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartwood Giant {3}{G}{G}
//! Creature — Giant, 4/4
//!
//! {T}, Sacrifice a Forest: This creature deals 2 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft ac7ebe5cd867: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
