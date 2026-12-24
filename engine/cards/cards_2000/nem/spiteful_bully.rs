// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiteful Bully {1}{B}
//! Creature — Phyrexian Zombie Mercenary, 3/3
//!
//! At the beginning of your upkeep, this creature deals 3 damage to target creature you control.
// End of the generated card header.
// Provisional (unread 900390304fb1, rulings, ui): `just set debt` says what is left to settle.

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
