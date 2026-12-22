// Generated from the card store by `just card header`: notes go below the end marker.
//! Betrayer's Bargain {1}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature or enchantment or pay {2}.
//! Betrayer's Bargain deals 5 damage to target creature. If that creature would die this turn,
//! exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICE: CostPart =
    CostPart::sacrifice(Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)));

pub static CARD: CardDef = Printed::BetrayersBargain
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&SACRIFICE),
        Cost::mana(ManaCost::generic(2)),
    ])])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
