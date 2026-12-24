// Generated from the card store by `just card header`: notes go below the end marker.
//! Obliterating Bolt {1}{R}
//! Sorcery
//!
//! Obliterating Bolt deals 4 damage to target creature or planeswalker. If that creature or
//! planeswalker would die this turn, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObliteratingBolt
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
                amount: Amount::Fixed(4),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();
