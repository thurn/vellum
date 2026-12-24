// Generated from the card store by `just card header`: notes go below the end marker.
//! Tor Wauki {2}{B}{B}{R}
//! Legendary Creature — Human Archer, 3/3
//!
//! {T}: Tor Wauki deals 2 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 5726ea4070e7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorWauki
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
