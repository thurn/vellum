// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultimate Alliance {W}
//! Instant
//!
//! Ultimate Alliance deals damage equal to the number of creatures you control to target creature.
// End of the generated card header.
// Provisional (unread 1fb300100283, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UltimateAlliance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
