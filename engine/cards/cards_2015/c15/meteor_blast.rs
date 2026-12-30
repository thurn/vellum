// Generated from the card store by `just card header`: notes go below the end marker.
//! Meteor Blast {X}{R}{R}{R}
//! Sorcery
//!
//! Meteor Blast deals 4 damage to each of X targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MeteorBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::PermanentOrPlayer,
            Filter::Types(
                Types::CREATURE
                    .union(Types::PLANESWALKER)
                    .union(Types::BATTLE),
            ),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Fixed(4),
        })])
    .card();
