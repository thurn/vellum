// Generated from the card store by `just card header`: notes go below the end marker.
//! Withering Wisps {1}{B}{B}
//! Enchantment
//!
//! At the beginning of the end step, if no creatures are on the battlefield, sacrifice this
//! enchantment.
//! {B}: This enchantment deals 1 damage to each creature and each player. Activate no more times
//! each turn than the number of snow Swamps you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Snow Swamps you control."
const SNOW_SWAMPS: Objects = permanents(Filter::All(&[
    Filter::Supertypes(Supertypes::SNOW),
    Filter::Subtype(Subtype::Swamp),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::WitheringWisps
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sacrifice(this())),
        Ability::activated(Cost::mana(mana("{B}")))
            .effect(&Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(1),
            })
            .activate_no_more_times_than(&Amount::Count(&SNOW_SWAMPS)),
    ])
    .card();
