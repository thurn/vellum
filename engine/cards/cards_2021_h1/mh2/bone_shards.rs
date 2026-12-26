// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Shards {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature or discard a card.
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneShards
    .additional_cost(&[CostPart::OneOf(&[
        Cost::of_parts(&[CostPart::sacrifice(creature())]),
        Cost::of_parts(&[CostPart::discard(Filter::Any)]),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ])))
        .effect(&destroy(target()))])
    .card();
