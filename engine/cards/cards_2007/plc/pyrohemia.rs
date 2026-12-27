// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrohemia {2}{R}{R}
//! Enchantment
//!
//! At the beginning of the end step, if no creatures are on the battlefield, sacrifice this
//! enchantment.
//! {R}: This enchantment deals 1 damage to each creature and each player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pyrohemia
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sacrifice(this())),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
