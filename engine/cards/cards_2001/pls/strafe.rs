// Generated from the card store by `just card header`: notes go below the end marker.
//! Strafe {R}
//! Sorcery
//!
//! Strafe deals 3 damage to target nonred creature.
// End of the generated card header.
// Provisional (unread 21fa8bf26641, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Strafe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::RED)),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
