// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth's Smite {W}
//! Instant
//!
//! Elspeth's Smite deals 3 damage to target attacking or blocking creature. If that creature would
//! die this turn, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElspethsSmite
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
                amount: Amount::Fixed(3),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
