// Generated from the card store by `just card header`: notes go below the end marker.
//! Slash of Light {1}{W}
//! Instant
//!
//! Slash of Light deals damage equal to the number of creatures you control plus the number of
//! Equipment you control to target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// An Equipment that is also a creature counts twice, once in each number.
const DAMAGE: Amount = Amount::Sum(
    &Amount::Count(&permanents(creature_you_control())),
    &Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        yours(),
    ]))),
);

pub static CARD: CardDef = Printed::SlashOfLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: DAMAGE,
        })])
    .card();
