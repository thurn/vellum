// Generated from the card store by `just card header`: notes go below the end marker.
//! Into the Maw of Hell {4}{R}{R}
//! Sorcery
//!
//! Destroy target land. Into the Maw of Hell deals 13 damage to target creature.
// End of the generated card header.
// Provisional (unread 14daf4e56ea6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntoTheMawOfHell
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
            TargetSpec::creature(),
        ])
        .effect(&sequence(&[
            destroy(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(nth_target(1)),
                amount: Amount::Fixed(13),
            },
        ]))])
    .card();
