// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Harvest {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature or pay {3}{B}.
//! Destroy target creature or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart = CostPart::sacrifice(creature());

pub static CARD: CardDef = Printed::SparkHarvest
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&SACRIFICE),
        Cost::mana(mana("{3}{B}")),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE.union(Types::PLANESWALKER),
        )))
        .effect(&destroy(target()))])
    .card();
