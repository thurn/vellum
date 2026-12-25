// Generated from the card store by `just card header`: notes go below the end marker.
//! Swelter {3}{R}
//! Sorcery
//!
//! Swelter deals 2 damage to each of two target creatures.
// End of the generated card header.
// Provisional (unread 337552ebd358, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Swelter
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])
    .card();
