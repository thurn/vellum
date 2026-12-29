// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Bloodsucker {1}{B}
//! Creature — Vampire, 1/2
//!
//! At the beginning of your upkeep, this creature deals 1 damage to each opponent. You gain life
//! equal to the damage dealt this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreepingBloodsucker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .recipient_first()
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Fixed(1),
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::ThatMany,
                },
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
