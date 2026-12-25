// Generated from the card store by `just card header`: notes go below the end marker.
//! Elite Javelineer {2}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever this creature blocks, it deals 1 damage to target attacking creature.
// End of the generated card header.
// Provisional (unread 8ba5bfdf87f7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EliteJavelineer
    .abilities(&[Ability::triggered(&Trigger::BLOCKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();
