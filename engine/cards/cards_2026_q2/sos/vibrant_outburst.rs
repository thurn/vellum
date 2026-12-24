// Generated from the card store by `just card header`: notes go below the end marker.
//! Vibrant Outburst {U}{R}
//! Instant
//!
//! Vibrant Outburst deals 3 damage to any target. Tap up to one target creature.
// End of the generated card header.
// Provisional (unread ce82318b3fe2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VibrantOutburst
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::any_target(),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            Effect::Tap(nth_target(1)),
        ]))])
    .card();
