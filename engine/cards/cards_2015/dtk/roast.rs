// Generated from the card store by `just card header`: notes go below the end marker.
//! Roast {1}{R}
//! Sorcery
//!
//! Roast deals 5 damage to target creature without flying.
// End of the generated card header.
// Provisional (unread 5e945f641f24, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Roast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
