// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Payment {W}{B}
//! Instant
//!
//! As an additional cost to cast this spell, pay 5 life or sacrifice a creature or enchantment.
//! Destroy target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart =
    CostPart::sacrifice(Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)));

pub static CARD: CardDef = Printed::FinalPayment
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::Life(5)),
        Cost::part(&SACRIFICE),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
