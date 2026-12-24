// Generated from the card store by `just card header`: notes go below the end marker.
//! Strangle {R}
//! Sorcery
//!
//! Strangle deals 3 damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (unread 47b1008e7139, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Strangle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
