// Generated from the card store by `just card header`: notes go below the end marker.
//! Bullseye, Death Dealer {2}{B/R}
//! Legendary Creature — Human Assassin Villain, 2/3
//!
//! When Bullseye enters, you may sacrifice an artifact or discard a nonland card. When you do,
//! Bullseye deals 2 damage to any target.
//! {3}, {T}, Sacrifice an artifact or discard a nonland card: Bullseye deals 2 damage to any
//! target.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE_OR_DISCARD: CostPart = CostPart::OneOf(&[
    Cost::part(&CostPart::sacrifice(Filter::Types(Types::ARTIFACT))),
    Cost::part(&CostPart::discard(Filter::Not(&Filter::Types(Types::LAND)))),
]);

pub static CARD: CardDef = Printed::BullseyeDeathDealer
    .abilities(&[
        when_enters(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[SACRIFICE_OR_DISCARD])),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, SACRIFICE_OR_DISCARD],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
