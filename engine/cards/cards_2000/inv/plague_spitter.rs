// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Spitter {2}{B}
//! Creature — Phyrexian Horror, 2/2
//!
//! At the beginning of your upkeep, this creature deals 1 damage to each creature and each player.
//! When this creature dies, it deals 1 damage to each creature and each player.
// End of the generated card header.
// Provisional (unread 4b17dd1dcdf0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueSpitter
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::DealDamage {
                to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(1),
            },
        ),
        Ability::triggered(&Trigger::DIES).effect(&Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(1),
        }),
    ])
    .card();
