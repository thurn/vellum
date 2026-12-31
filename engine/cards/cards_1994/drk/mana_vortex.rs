// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Vortex {1}{U}{U}
//! Enchantment
//!
//! When you cast this spell, counter it unless you sacrifice a land.
//! At the beginning of each player's upkeep, that player sacrifices a land of their choice.
//! When there are no lands on the battlefield, sacrifice this enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaVortex
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&unless(
                &counter(this()),
                you(),
                Cost::part(&CostPart::sacrifice(Filter::Types(Types::LAND))),
            )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sacrifice_chosen(that_player(), Filter::Types(Types::LAND), 1),
        ),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::Types(Types::LAND))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();
