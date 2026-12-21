// Generated from the card store by `just card header`: notes go below the end marker.
//! Strangle {R}
//! Sorcery
//!
//! Strangle deals 3 damage to target creature or planeswalker.
// End of the generated card header.
// Phase draft 47b1008e7139: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
