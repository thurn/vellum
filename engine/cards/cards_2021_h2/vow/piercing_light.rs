// Generated from the card store by `just card header`: notes go below the end marker.
//! Piercing Light {W}
//! Instant
//!
//! Piercing Light deals 2 damage to target attacking or blocking creature. Scry 1. (Look at the top
//! card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Phase draft 3fc34ff70f16: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiercingLight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            scry(you(), 1),
        ]))])
    .card();
