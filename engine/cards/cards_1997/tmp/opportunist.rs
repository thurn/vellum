// Generated from the card store by `just card header`: notes go below the end marker.
//! Opportunist {2}{R}
//! Creature — Human Soldier, 2/2
//!
//! {T}: This creature deals 1 damage to target creature that was dealt damage this turn.
// End of the generated card header.
// Provisional (unread 8155cbcb41ad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Opportunist
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::DealtDamageThisTurn]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();
