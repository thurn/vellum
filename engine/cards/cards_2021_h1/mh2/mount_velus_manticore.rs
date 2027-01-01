// Generated from the card store by `just card header`: notes go below the end marker.
//! Mount Velus Manticore {2}{R}{R}
//! Enchantment Creature — Manticore, 3/4
//!
//! At the beginning of combat on your turn, you may discard a card. When you do, this creature
//! deals X damage to any target, where X is the number of card types the discarded card has.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MountVelusManticore
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may(you(), &discard(you(), 1)),
                reflexive_carrying_objects(Condition::Did, 1, &Objects::Discarded),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Distinct(Quality::CardType, &Objects::Carried),
            })
            .where_x(),
    ])
    .card();
