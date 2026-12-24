// Generated from the card store by `just card header`: notes go below the end marker.
//! Divebomber Griffin {3}{W}{W}
//! Creature — Griffin, 3/2
//!
//! Flying
//! {T}, Sacrifice this creature: It deals 3 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread a0d2990394f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivebomberGriffin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
