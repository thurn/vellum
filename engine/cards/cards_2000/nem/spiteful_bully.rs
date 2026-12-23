// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Bully {1}{B}
//! Creature — Phyrexian Zombie Mercenary, 3/3
//!
//! At the beginning of your upkeep, this creature deals 3 damage to target creature you control.
// End of the generated card header.
// Phase draft 900390304fb1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpitefulBully
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
    ])
    .card();
