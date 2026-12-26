// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Javelineer {R}
//! Creature — Goblin Warrior, 1/1
//!
//! Haste
//! Whenever this creature becomes blocked, it deals 1 damage to target creature blocking it.
// End of the generated card header.
// Provisional (unread 209bd3a7f853, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinJavelineer
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &this()),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
