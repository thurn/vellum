// Generated from the card store by `just card header`: notes go below the end marker.
//! Razormane Masticore {5}
//! Artifact Creature — Masticore, 5/5
//!
//! First strike (This creature deals combat damage before creatures without first strike.)
//! At the beginning of your upkeep, sacrifice this creature unless you discard a card.
//! At the beginning of your draw step, you may have this creature deal 3 damage to target creature.
// End of the generated card header.
// Provisional (unread 156a0ed7fa30, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazormaneMasticore
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::discard(Filter::Any)]),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
            )),
    ])
    .card();
