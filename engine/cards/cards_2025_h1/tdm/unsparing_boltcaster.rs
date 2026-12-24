// Generated from the card store by `just card header`: notes go below the end marker.
//! Unsparing Boltcaster {2}{R}
//! Creature — Ogre Wizard, 3/3
//!
//! When this creature enters, it deals 5 damage to target creature an opponent controls that was
//! dealt damage this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnsparingBoltcaster
    .abilities(&[when_enters(&Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(5),
    })
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            Filter::DealtDamageThisTurn,
        ]),
    ))])
    .card();
