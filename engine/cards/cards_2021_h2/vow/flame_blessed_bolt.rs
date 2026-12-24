// Generated from the card store by `just card header`: notes go below the end marker.
//! Flame-Blessed Bolt {R}
//! Instant
//!
//! Flame-Blessed Bolt deals 2 damage to target creature or planeswalker. If that creature or
//! planeswalker would die this turn, exile it instead.
// End of the generated card header.
// Provisional (unread c9957f5598cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlameBlessedBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
