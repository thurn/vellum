// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmatic Sinkhole {5}{R}
//! Instant
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Magmatic Sinkhole deals 5 damage to target creature or planeswalker.
// End of the generated card header.
// Phase draft 52312c97ae4c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaticSinkhole
    .keywords(Keywords::DELVE)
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
            amount: Amount::Fixed(5),
        })])
    .card();
