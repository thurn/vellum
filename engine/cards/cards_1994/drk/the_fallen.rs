// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fallen {1}{B}{B}{B}
//! Creature — Zombie, 2/3
//!
//! At the beginning of your upkeep, this creature deals 1 damage to each opponent and planeswalker
//! it has dealt damage to this game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFallen
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &Effect::DealDamage {
                to: Recipients::Both(
                    Players::DealtDamageByThis,
                    permanents(Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::DealtDamageByThis,
                    ])),
                ),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
