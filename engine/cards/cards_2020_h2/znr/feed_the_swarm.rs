// Generated from the card store by `just card header`: notes go below the end marker.
//! Feed the Swarm {1}{B}
//! Sorcery
//!
//! Destroy target creature or enchantment an opponent controls. You lose life equal to that
//! permanent's mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeedTheSwarm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            destroy(target()),
            Effect::LoseLife {
                player: you(),
                amount: Amount::ManaValue(target()),
            },
        ]))])
    .card();
