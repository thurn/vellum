// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Presence {2}{W}
//! Instant
//!
//! Dragon's Presence deals 5 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft 001accc3b004: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonsPresence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
