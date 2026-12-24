// Generated from the card store by `just card header`: notes go below the end marker.
//! Eaten Alive {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature or pay {3}{B}.
//! Exile target creature or planeswalker.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart = CostPart::sacrifice(Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::EatenAlive
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&SACRIFICE),
        Cost::mana(mana("{3}{B}")),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&exile(target()))])
    .card();
